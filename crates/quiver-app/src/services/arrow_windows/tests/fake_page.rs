use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

use crate::services::PageArgs;

pub(super) struct FakePage {
    pub args: PageArgs,
    pub from_host: UnboundedReceiver<HostToWindow>,
    pub to_host: UnboundedSender<WindowToHost>,
    pub killed: oneshot::Receiver<()>,
}

impl FakePage {
    pub fn told(&mut self) -> Vec<HostToWindow> {
        std::iter::from_fn(|| self.from_host.try_recv().ok()).collect()
    }
}
