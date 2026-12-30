use tokio::sync::oneshot;

use crate::saved_settings::SavedSettings;

pub(in crate::saved_settings) struct CleaningJob {
    pub(super) saved: SavedSettings,
    pub(super) hosts: Vec<String>,
    pub(super) done: oneshot::Sender<()>,
}

impl CleaningJob {
    pub(super) async fn run(self) {
        for host in &self.hosts {
            self.saved.delete_unused(host).await;
        }
        self.done.send(()).ok();
    }
}
