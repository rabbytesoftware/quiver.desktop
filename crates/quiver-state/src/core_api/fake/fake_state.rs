use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde_json::Value;

use super::{Call, FakeStreamHandle};
use crate::core_api::{ApiError, ApiResult, Method};

pub(super) type Reply = Result<ApiResult<Option<Value>>, ApiError>;
pub(super) type Responder =
    Arc<dyn Fn(Option<Value>) -> Pin<Box<dyn Future<Output = Reply> + Send>> + Send + Sync>;

#[derive(Default)]
pub(super) struct FakeState {
    pub(super) routes: HashMap<(Method, String), Responder>,
    pub(super) calls: Vec<Call>,
    pub(super) streams: Vec<(String, FakeStreamHandle)>,
    pub(super) failing_opens: HashMap<String, u32>,
    pub(super) first_messages: HashMap<String, String>,
    pub(super) reachable: bool,
    pub(super) active_host: String,
    pub(super) served_by: Vec<String>,
}

impl FakeState {
    pub(super) fn record_call(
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

    pub(super) fn responder(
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

    pub(super) fn take_refusal(
        &mut self,
        path: &str,
    ) -> bool {
        let Some(left) = self.failing_opens.get_mut(path).filter(|left| **left > 0) else {
            return false;
        };
        *left -= 1;
        true
    }

    pub(super) fn record_stream(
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
