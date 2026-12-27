use async_trait::async_trait;

use crate::core_api::PinnedApi;
use crate::store::search_pass::PlatformSource;

pub(super) struct MadeFor(pub Option<&'static str>);

#[async_trait]
impl PlatformSource for MadeFor {
    async fn platform_of(
        &self,
        _: &PinnedApi,
    ) -> Option<String> {
        self.0.map(Into::into)
    }
}
