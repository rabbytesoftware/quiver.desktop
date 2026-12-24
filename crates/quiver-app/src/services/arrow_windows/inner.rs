use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use quiver_arrow_host::{ArrowHosts, ArrowUpstream, ProtocolService};

use super::recorder::ProtocolLog;
use super::state::State;
use super::{PageLauncher, WindowEvent};

pub(super) struct Inner {
    pub launcher: Arc<dyn PageLauncher>,
    pub hosts: Arc<ArrowHosts>,
    pub protocol: ProtocolService,
    pub upstream: Arc<dyn ArrowUpstream>,
    pub log: Arc<ProtocolLog>,
    pub state: Mutex<State>,
}

impl Inner {
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn not_saved(
        &self,
        namespace: &str,
        name: Option<String>,
    ) {
        self.state().emit(WindowEvent::NotSaved {
            namespace: namespace.to_owned(),
            name,
        });
    }

    pub fn window_gone(
        &self,
        namespace: &str,
        generation: u64,
        event: WindowEvent,
    ) {
        let mut state = self.state();
        if state.windows.get(namespace).map(|w| w.generation) != Some(generation) {
            return;
        }
        state.close_window(namespace);
        state.emit(event);
    }
}
