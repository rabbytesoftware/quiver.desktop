use std::collections::HashMap;

use quiver_arrow_host::{HostToWindow, PageBounds};
use tokio::sync::mpsc::UnboundedSender;

use super::window::Window;
use super::WindowEvent;
use crate::e2e_bridge::state_changed;

#[derive(Default)]
pub(super) struct State {
    pub bounds: HashMap<String, PageBounds>,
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
            window.to_page.send(message).ok();
        }
    }

    pub fn close_window(
        &mut self,
        namespace: &str,
    ) {
        if let Some(window) = self.windows.remove(namespace) {
            window.pump.abort();
            state_changed();
        }
    }
}
