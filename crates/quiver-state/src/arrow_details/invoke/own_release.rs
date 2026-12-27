use async_trait::async_trait;

use crate::arrow_details::release_variables::ReleaseFailure;

#[async_trait]
pub trait OwnRelease: Send + Sync {
    async fn variables(
        &self,
        tag: Option<&str>,
        platform: &str,
    ) -> Result<Vec<(String, String)>, ReleaseFailure>;
}
