use std::collections::HashMap;

use quiver_arrow_host::{ArrowAppRegistry, HostToWindow, PageBounds};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinHandle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowEvent {
    Closed { namespace: String },
    Evicted { namespace: String },
}

pub(super) struct Window {
    pub generation: u64,
    pub to_helper: UnboundedSender<HostToWindow>,
    pub pump: JoinHandle<()>,
    pub _guard: Box<dyn Send>,
}

#[derive(Default)]
pub(super) struct State {
    pub registry: ArrowAppRegistry,
    pub bounds: HashMap<String, PageBounds>,
    pub covered: bool,
    pub windows: HashMap<String, Window>,
    pub subscribers: Vec<UnboundedSender<WindowEvent>>,
    pub next_generation: u64,
    pub shut_down: bool,
}

impl State {
    pub fn emit(
        &mut self,
        event: WindowEvent,
    ) {
        self.subscribers.retain(|tx| tx.send(event.clone()).is_ok());
    }

    pub fn tell(
        &self,
        namespace: &str,
        message: HostToWindow,
    ) {
        if let Some(window) = self.windows.get(namespace) {
            window.to_helper.send(message).ok();
        }
    }

    pub fn close_window(
        &mut self,
        namespace: &str,
    ) -> bool {
        let Some(window) = self.windows.remove(namespace) else {
            return false;
        };
        let _ = window.to_helper.send(HostToWindow::Close);
        window.pump.abort();
        true
    }
}
