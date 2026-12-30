use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::services::PageArgs;

#[derive(Default)]
pub struct Launched {
    pub args: Vec<PageArgs>,
    pub told: Vec<UnboundedReceiver<HostToWindow>>,
    pub pages: Vec<UnboundedSender<WindowToHost>>,
}
