use async_trait::async_trait;

use crate::core_api::PinnedApi;

#[async_trait]
pub trait PlatformSource: Send + Sync {
    async fn platform_of(
        &self,
        pinned: &PinnedApi,
    ) -> Option<String>;
}
