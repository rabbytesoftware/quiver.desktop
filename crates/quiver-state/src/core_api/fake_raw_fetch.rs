use async_trait::async_trait;
use serde_json::json;

use super::{ApiError, CoreApi, FakeCoreApi, Method};
use crate::transport::api::{RawFetch, RawResponse};

#[async_trait]
impl RawFetch for FakeCoreApi {
    async fn fetch(
        &self,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<RawResponse, ApiError> {
        let body = body.map(|body| serde_json::from_str(&body)).transpose();
        let body = body.map_err(|error| ApiError::transport(error.to_string()))?;
        let answer = self.request(method, path, body).await?;
        Ok(RawResponse {
            status: answer.status,
            status_text: String::new(),
            proxy_error: false,
            body: json!({"success": true, "data": answer.data}).to_string(),
        })
    }
}
