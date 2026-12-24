use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{mpsc, Notify};

use super::fake_stream::FakeStream;
use super::fake_stream_handle::FakeStreamHandle;
use super::{ApiError, ApiResult, CoreApi, CoreStream, Method, PinnedApi};
use crate::domain::LOCAL_CONNECTION_ID;

type Reply = Result<ApiResult<Option<Value>>, ApiError>;
type Responder =
    Arc<dyn Fn(Option<Value>) -> Pin<Box<dyn Future<Output = Reply> + Send>> + Send + Sync>;

/// One recorded call.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub method: Method,
    pub path: String,
    pub body: Option<Value>,
}

#[derive(Default)]
struct Inner {
    routes: HashMap<(Method, String), Responder>,
    calls: Vec<Call>,
    streams: Vec<(String, FakeStreamHandle)>,
    failing_opens: HashMap<String, u32>,
    first_messages: HashMap<String, String>,
    reachable: bool,
    active_host: String,
    served_by: Vec<String>,
}

impl Inner {
    fn record_call(
        &mut self,
        method: Method,
        path: &str,
        body: Option<Value>,
        pinned: Option<&str>,
    ) {
        let host = pinned.unwrap_or(&self.active_host).to_string();
        self.served_by.push(host);
        self.calls.push(Call {
            method,
            path: path.to_string(),
            body,
        });
    }

    fn responder(
        &self,
        method: Method,
        path: &str,
    ) -> Option<Responder> {
        let route = path.split('?').next().unwrap_or(path);
        self.routes
            .get(&(method, path.to_string()))
            .or_else(|| self.routes.get(&(method, route.to_string())))
            .cloned()
    }

    fn take_refusal(
        &mut self,
        path: &str,
    ) -> bool {
        let Some(left) = self.failing_opens.get_mut(path).filter(|left| **left > 0) else {
            return false;
        };
        *left -= 1;
        true
    }

    fn record_stream(
        &mut self,
        path: &str,
        handle: FakeStreamHandle,
    ) {
        if let Some(text) = self.first_messages.get(path) {
            handle.send_text(text.clone());
        }
        self.streams.push((path.to_string(), handle));
    }
}

#[derive(Clone, Default)]
pub struct FakeCoreApi {
    inner: Arc<Mutex<Inner>>,
    opened: Arc<Notify>,
    called: Arc<Notify>,
    pinned: Option<String>,
}

impl FakeCoreApi {
    pub fn new() -> Self {
        let fake = Self::default();
        fake.lock().reachable = true;
        fake.set_active_host(LOCAL_CONNECTION_ID);
        fake
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Answers `method path` with `data` and a 200.
    pub fn route(
        &self,
        method: Method,
        path: &str,
        data: Value,
    ) {
        self.route_status(method, path, 200, Some(data));
    }

    pub fn route_status(
        &self,
        method: Method,
        path: &str,
        status: u16,
        data: Option<Value>,
    ) {
        self.route_fn(method, path, move |_| {
            let data = data.clone();
            async move { Ok(ApiResult { status, data }) }
        });
    }

    pub fn route_error(
        &self,
        method: Method,
        path: &str,
        status: u16,
        message: &str,
    ) {
        let message = message.to_string();
        self.route_fn(method, path, move |_| {
            let message = message.clone();
            async move { Err(ApiError::new(message, status)) }
        });
    }

    /// Answers through a future, so a test can park the reply until it is ready (see `Gate`).
    pub fn route_fn<F, Fut>(
        &self,
        method: Method,
        path: &str,
        f: F,
    ) where
        F: Fn(Option<Value>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Reply> + Send + 'static,
    {
        let responder: Responder = Arc::new(move |body| Box::pin(f(body)));
        self.lock()
            .routes
            .insert((method, path.to_string()), responder);
    }

    pub fn set_active_host(
        &self,
        host: &str,
    ) {
        self.lock().active_host = host.into();
    }

    pub fn calls_on(
        &self,
        host: &str,
    ) -> Vec<Call> {
        let inner = self.lock();
        let calls = inner.calls.iter().zip(&inner.served_by);
        calls
            .filter(|(_, served_by)| *served_by == host)
            .map(|(call, _)| call.clone())
            .collect()
    }

    pub fn set_reachable(
        &self,
        reachable: bool,
    ) {
        self.lock().reachable = reachable;
    }

    /// The next `count` opens of `path` fail to connect.
    pub fn fail_opens(
        &self,
        path: &str,
        count: u32,
    ) {
        self.lock().failing_opens.insert(path.into(), count);
    }

    pub fn send_to_open_streams(
        &self,
        path: &str,
        text: &str,
    ) {
        self.lock()
            .streams
            .iter()
            .filter(|(p, _)| p == path)
            .for_each(|(_, stream)| stream.send_text(text));
    }

    pub fn send_on_open(
        &self,
        path: &str,
        text: &str,
    ) {
        self.lock().first_messages.insert(path.into(), text.into());
    }

    pub fn calls(&self) -> Vec<Call> {
        self.lock().calls.clone()
    }

    pub fn calls_to(
        &self,
        method: Method,
        path: &str,
    ) -> usize {
        self.lock()
            .calls
            .iter()
            .filter(|c| c.method == method && c.path == path)
            .count()
    }

    pub fn bodies(
        &self,
        method: Method,
        path: &str,
    ) -> Vec<Value> {
        let calls = self.calls().into_iter();
        let is_wanted = |call: &Call| call.method == method && call.path == path;
        calls
            .filter(is_wanted)
            .filter_map(|call| call.body)
            .collect()
    }

    pub async fn wait_call(
        &self,
        method: Method,
        path: &str,
    ) {
        self.wait_calls(method, path, 1).await;
    }

    pub async fn wait_calls(
        &self,
        method: Method,
        path: &str,
        count: usize,
    ) {
        loop {
            let called = self.called.notified();
            if self.calls_to(method, path) >= count {
                return;
            }
            called.await;
        }
    }

    /// How many streams were opened on `path` so far.
    pub fn open_count(
        &self,
        path: &str,
    ) -> usize {
        self.lock()
            .streams
            .iter()
            .filter(|(p, _)| p == path)
            .count()
    }

    /// Waits (on a signal, never a timer) until the `index`th stream of `path` has been opened.
    pub async fn wait_stream(
        &self,
        path: &str,
        index: usize,
    ) -> FakeStreamHandle {
        loop {
            let notified = self.opened.notified();
            if let Some(handle) = self.stream(path, index) {
                return handle;
            }
            notified.await;
        }
    }

    pub fn stream(
        &self,
        path: &str,
        index: usize,
    ) -> Option<FakeStreamHandle> {
        self.lock()
            .streams
            .iter()
            .filter(|(p, _)| p == path)
            .nth(index)
            .map(|(_, h)| h.clone())
    }
}

#[async_trait]
impl CoreApi for FakeCoreApi {
    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Reply {
        let responder = {
            let mut inner = self.lock();
            inner.record_call(method, path, body.clone(), self.pinned.as_deref());
            inner.responder(method, path)
        };
        self.called.notify_waiters();
        let Some(respond) = responder else {
            return Err(ApiError::new(format!("no route for {method} {path}"), 404));
        };
        respond(body).await
    }

    async fn open_stream(
        &self,
        path: &str,
    ) -> Result<Box<dyn CoreStream>, ApiError> {
        let (tx, rx) = mpsc::unbounded_channel();
        let refused = {
            let mut inner = self.lock();
            inner.record_stream(path, FakeStreamHandle::new(tx));
            inner.take_refusal(path)
        };
        self.opened.notify_waiters();
        if refused {
            return Err(ApiError::transport("connection refused"));
        }
        Ok(Box::new(FakeStream::new(rx)))
    }

    async fn pin(&self) -> PinnedApi {
        let host = self.lock().active_host.clone();
        let pinned = Arc::new(Self {
            pinned: Some(host.clone()),
            ..self.clone()
        });
        PinnedApi {
            host,
            api: pinned.clone(),
            raw: pinned,
        }
    }

    async fn is_reachable(&self) -> bool {
        self.lock().reachable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::CoreApiExt;

    #[tokio::test]
    async fn routes_answer_and_calls_are_logged() {
        let api = FakeCoreApi::new();
        api.route(Method::Get, "/v0/x", serde_json::json!({"a": 1}));
        assert_eq!(
            api.get_json("/v0/x").await.unwrap(),
            serde_json::json!({"a": 1})
        );
        assert_eq!(
            api.get_json("/v0/x?limit=1").await.unwrap(),
            serde_json::json!({"a": 1})
        );
        assert_eq!(api.get_json("/v0/missing").await.unwrap_err().status, 404);
        assert_eq!(api.calls().len(), 3);
    }
}
