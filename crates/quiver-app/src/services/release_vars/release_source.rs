use async_trait::async_trait;
use quiver_release::ResolvedAsset;

use super::BuildInfo;

#[async_trait]
pub trait ReleaseSource: Send + Sync {
    async fn resolve_release_asset(
        &self,
        tag: Option<&str>,
        platform: &str,
    ) -> Result<ResolvedAsset, quiver_release::Error>;

    fn build_info(&self) -> BuildInfo;
}
