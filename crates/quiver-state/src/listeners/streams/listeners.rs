use std::sync::Arc;

use tokio::task::JoinHandle;

use super::Listening;

pub struct Listeners {
    pub(super) inner: Arc<Listening>,
    pub(super) task: JoinHandle<()>,
}

impl Drop for Listeners {
    fn drop(&mut self) {
        self.task.abort();
        self.inner.stop_streams();
    }
}
