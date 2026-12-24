use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub struct HelperLink {
    pub to_helper: UnboundedSender<HostToWindow>,
    pub from_helper: UnboundedReceiver<WindowToHost>,
    pub guard: Box<dyn Send>,
}
