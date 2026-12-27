use async_trait::async_trait;

use super::*;

type AskedRelease = (Option<String>, String);

#[derive(Clone, Default)]
pub(super) struct FakeRelease {
    pub(super) asked: Arc<Mutex<Vec<AskedRelease>>>,
    pub(super) failure: Arc<Mutex<Option<ReleaseFailure>>>,
}

#[async_trait]
impl OwnRelease for FakeRelease {
    async fn variables(
        &self,
        tag: Option<&str>,
        platform: &str,
    ) -> std::result::Result<Vec<(String, String)>, ReleaseFailure> {
        let asked = (tag.map(str::to_string), platform.to_string());
        self.asked.lock().unwrap().push(asked);
        if let Some(failure) = self.failure.lock().unwrap().clone() {
            return Err(failure);
        }
        release_variables("q.tgz", "v2", "https://example.test/q.tgz", "ab12")
    }
}
