use async_trait::async_trait;
use quiver_state::arrow_details::invoke::OwnRelease;
use quiver_state::arrow_details::release_variables::ReleaseFailure;

pub(super) struct NoRelease;

#[async_trait]
impl OwnRelease for NoRelease {
    async fn variables(
        &self,
        _: Option<&str>,
        _: &str,
    ) -> Result<Vec<(String, String)>, ReleaseFailure> {
        Ok(Vec::new())
    }
}
