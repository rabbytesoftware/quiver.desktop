use async_trait::async_trait;
use quiver_state::core_api::{ApiError, Method};
use quiver_state::transport::api::{RawFetch, RawResponse};

pub struct NeverAnswers;

#[async_trait]
impl RawFetch for NeverAnswers {
    async fn fetch(
        &self,
        _: Method,
        _: &str,
        _: Option<String>,
    ) -> Result<RawResponse, ApiError> {
        std::future::pending().await
    }
}
