use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub struct PageChannels {
    pub to_page: UnboundedSender<HostToWindow>,
    pub from_page: UnboundedReceiver<WindowToHost>,
    pub guard: Box<dyn Send>,
}
