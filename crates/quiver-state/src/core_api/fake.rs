use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{mpsc, Notify};

use super::fake_stream::{FakeStream, FakeStreamHandle};
use super::{ApiError, ApiResult, CoreApi, CoreStream, Method};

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
    greetings: HashMap<String, String>,
    reachable: bool,
}

impl Inner {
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
        if let Some(text) = self.greetings.get(path) {
            handle.send_text(text.clone());
        }
        self.streams.push((path.to_string(), handle));
    }
}

/// In-memory [`CoreApi`] for tests: canned routes, a call log, and streams the test drives by hand.
#[derive(Clone, Default)]
pub struct FakeCoreApi {
    inner: Arc<Mutex<Inner>>,
    opened: Arc<Notify>,
}

impl FakeCoreApi {
    pub fn new() -> Self {
        let fake = Self::default();
        fake.lock().reachable = true;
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

    pub fn greet(
        &self,
        path: &str,
        text: &str,
    ) {
        self.lock().greetings.insert(path.into(), text.into());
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
            inner.calls.push(Call {
                method,
                path: path.to_string(),
                body: body.clone(),
            });
            inner.responder(method, path)
        };
        match responder {
            Some(r) => r(body).await,
            None => Err(ApiError::new(format!("no route for {method} {path}"), 404)),
        }
    }

    async fn open_stream(
        &self,
        path: &str,
    ) -> Result<Box<dyn CoreStream>, ApiError> {
        let (tx, rx) = mpsc::unbounded_channel();
        let refused = self.lock().take_refusal(path);
        self.lock().record_stream(path, FakeStreamHandle::new(tx));
        self.opened.notify_waiters();
        if refused {
            return Err(ApiError::transport("connection refused"));
        }
        Ok(Box::new(FakeStream::new(rx)))
    }

    async fn is_reachable(&self) -> bool {
        self.lock().reachable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::{CloseInfo, CoreApiExt, StreamEvent};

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

    #[tokio::test]
    async fn streams_are_driven_by_the_test() {
        let api = FakeCoreApi::new();
        let mut stream = api.open_stream("/v0/arrow").await.unwrap();
        let handle = api.wait_stream("/v0/arrow", 0).await;
        handle.send_text("hi");
        handle.close(Some((1000, "completed")));
        assert_eq!(stream.next().await, StreamEvent::Message("hi".into()));
        assert_eq!(
            stream.next().await,
            StreamEvent::Closed(Some(CloseInfo {
                code: 1000,
                reason: "completed".into()
            }))
        );
    }
}
