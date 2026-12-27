use async_trait::async_trait;
use quiver_release::ResolvedAsset;

use super::{BuildInfo, ReleaseSource};

pub struct NativeReleaseSource {
    info: BuildInfo,
}

impl NativeReleaseSource {
    pub fn new() -> Self {
        Self {
            info: BuildInfo::baked(),
        }
    }
}

impl Default for NativeReleaseSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ReleaseSource for NativeReleaseSource {
    async fn resolve_release_asset(
        &self,
        tag: Option<&str>,
        platform: &str,
    ) -> Result<ResolvedAsset, quiver_release::Error> {
        quiver_release::resolve_own_release(tag, platform).await
    }

    fn build_info(&self) -> BuildInfo {
        self.info.clone()
    }
}
