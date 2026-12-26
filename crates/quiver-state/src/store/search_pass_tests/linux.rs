use async_trait::async_trait;

use crate::store::search_pass::PlatformSource;

pub(super) struct Linux;

#[async_trait]
impl PlatformSource for Linux {
    async fn platform(&self) -> String {
        "linux/amd64".into()
    }
}
