use std::sync::Arc;

use tokio::task::JoinHandle;

use super::page_job::PageJob;
use super::thread::PageThread;

pub(super) struct PageGuard {
    pub thread: Arc<dyn PageThread>,
    pub id: u64,
    pub tasks: [JoinHandle<()>; 2],
}

impl Drop for PageGuard {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
        self.thread.post(PageJob::Destroy(self.id));
    }
}
