use std::sync::Arc;

use async_trait::async_trait;
use quiver_state::arrow_details::invoke::OwnRelease;
use quiver_state::arrow_details::release_variables::ReleaseFailure;

use super::release_vars::{asset_variables, ReleaseSource};

pub(super) struct ReleaseOfThisApp {
    source: Arc<dyn ReleaseSource>,
}

impl ReleaseOfThisApp {
    pub(super) fn new(source: Arc<dyn ReleaseSource>) -> Self {
        Self { source }
    }
}

#[async_trait]
impl OwnRelease for ReleaseOfThisApp {
    async fn variables(
        &self,
        tag: Option<&str>,
        platform: &str,
    ) -> Result<Vec<(String, String)>, ReleaseFailure> {
        asset_variables(self.source.as_ref(), tag, platform).await
    }
}
