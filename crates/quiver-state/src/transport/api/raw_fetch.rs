use async_trait::async_trait;

use super::RawResponse;
use crate::core_api::{ApiError, Method};

#[async_trait]
pub trait RawFetch: Send + Sync {
    async fn fetch(
        &self,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<RawResponse, ApiError>;
}
