use async_trait::async_trait;
use quiver_state::core_api::{ApiError, Method};
use quiver_state::transport::api::{RawFetch, RawResponse};
use serde_json::{json, Value};
use tokio::sync::mpsc;

pub struct TakesPatches(pub mpsc::UnboundedSender<Value>);

#[async_trait]
impl RawFetch for TakesPatches {
    async fn fetch(
        &self,
        _: Method,
        _: &str,
        body: Option<String>,
    ) -> Result<RawResponse, ApiError> {
        let patch = serde_json::from_str(&body.unwrap()).unwrap();
        self.0.send(patch).unwrap();
        Ok(RawResponse {
            status: 200,
            status_text: String::new(),
            proxy_error: false,
            body: json!({"data": {"applied": [], "rejected": []}}).to_string(),
        })
    }
}
