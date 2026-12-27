use async_trait::async_trait;

use crate::store::search_pass::PlatformSource;

pub(super) struct MadeFor(pub Option<&'static str>);

#[async_trait]
impl PlatformSource for MadeFor {
    async fn platform(&self) -> Option<String> {
        self.0.map(Into::into)
    }
}
