use async_trait::async_trait;
use quiver_state::store::search_pass::PlatformSource;

pub(super) struct NativePlatform;

#[async_trait]
impl PlatformSource for NativePlatform {
    async fn platform(&self) -> String {
        quiver_platform::platform_key()
    }
}
