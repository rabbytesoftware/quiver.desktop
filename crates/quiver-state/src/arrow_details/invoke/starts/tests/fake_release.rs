use async_trait::async_trait;

use super::*;

#[derive(Clone, Default)]
pub(super) struct FakeRelease {
    pub(super) asked: Arc<Mutex<Vec<Option<String>>>>,
    pub(super) failure: Arc<Mutex<Option<ReleaseFailure>>>,
}

#[async_trait]
impl OwnRelease for FakeRelease {
    async fn variables(
        &self,
        tag: Option<&str>,
    ) -> std::result::Result<Vec<(String, String)>, ReleaseFailure> {
        self.asked.lock().unwrap().push(tag.map(str::to_string));
        if let Some(failure) = self.failure.lock().unwrap().clone() {
            return Err(failure);
        }
        release_variables("q.tgz", "v2", "https://example.test/q.tgz", "ab12")
    }
}
