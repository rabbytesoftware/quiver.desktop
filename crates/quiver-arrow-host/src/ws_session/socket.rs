use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinHandle;

use super::to_socket::ToSocket;

pub(super) struct Socket {
    pub commands: UnboundedSender<ToSocket>,
    pub task: JoinHandle<()>,
}

impl Drop for Socket {
    fn drop(&mut self) {
        self.task.abort();
    }
}
