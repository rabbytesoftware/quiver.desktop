pub mod cover;
mod embedded;
mod launcher;
mod own_window;
mod pump;
mod recorder;
mod state;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use quiver_arrow_host::{
    app_url, ArrowHosts, ArrowUpstream, HostToWindow, PageBounds, ProtocolService, WsSession,
};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

pub(crate) use embedded::Arrival;
pub use embedded::{EmbeddedPages, PageHome, PageLook, ParentHandle};
pub use launcher::{HelperArgs, HelperLauncher, HelperLink};
pub use own_window::{OwnWindows, OwnWindowsDeps};
pub use state::WindowEvent;

use pump::Pump;
use recorder::ProtocolLog;
use state::{State, Window};

use crate::services::Result;
pub(super) struct Inner {
    launcher: Arc<dyn HelperLauncher>,
    hosts: Arc<ArrowHosts>,
    protocol: ProtocolService,
    upstream: Arc<dyn ArrowUpstream>,
    log: Arc<ProtocolLog>,
    state: Mutex<State>,
}

impl Inner {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn window_gone(
        &self,
        namespace: &str,
        generation: u64,
    ) {
        let mut state = self.state();
        if state.windows.get(namespace).map(|w| w.generation) != Some(generation) {
            return;
        }
        state.close_window(namespace);
        state.registry.stop(namespace);
        state.emit(WindowEvent::Closed {
            namespace: namespace.to_string(),
        });
    }
}

#[derive(Clone)]
pub struct ArrowWindows {
    inner: Arc<Inner>,
}

impl ArrowWindows {
    pub fn new(
        launcher: Arc<dyn HelperLauncher>,
        hosts: Arc<ArrowHosts>,
        upstream: Arc<dyn ArrowUpstream>,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                launcher,
                protocol: ProtocolService::new(hosts.clone(), upstream.clone()),
                upstream,
                hosts,
                log: Arc::default(),
                state: Mutex::default(),
            }),
        }
    }

    pub fn subscribe(&self) -> UnboundedReceiver<WindowEvent> {
        let (tx, rx) = unbounded_channel();
        self.inner.state().subscribers.push(tx);
        rx
    }

    pub async fn show(
        &self,
        namespace: &str,
        title: &str,
    ) -> Result<()> {
        let mut state = self.inner.state();
        if state.shut_down {
            return Ok(());
        }
        let previous = state.registry.visible().map(str::to_owned);
        let shown = state.registry.show(namespace);
        if let Some(previous) = previous.filter(|p| p != namespace) {
            if let Some(window) = state.windows.get(&previous) {
                let _ = window
                    .to_helper
                    .send(HostToWindow::Visible { visible: false });
            }
        }
        for evicted in &shown.evicted {
            if state.close_window(evicted) {
                state.emit(WindowEvent::Evicted {
                    namespace: evicted.clone(),
                });
            }
        }
        let covered = state.covered;
        if let Some(window) = state.windows.get(namespace) {
            let _ = window
                .to_helper
                .send(HostToWindow::Visible { visible: !covered });
            return Ok(());
        }

        let args = HelperArgs {
            url: app_url(&self.inner.hosts.register(namespace)),
            title: title.to_string(),
            home: PageHome::MainWindow,
        };
        if let Err(error) = self.launch(&mut state, namespace, &args) {
            state.registry.stop(namespace);
            return Err(error);
        }
        let visible = !state.covered;
        state.tell(namespace, HostToWindow::Visible { visible });
        Ok(())
    }

    pub fn open_in(
        &self,
        namespace: &str,
        title: &str,
        parent: ParentHandle,
    ) -> Result<()> {
        let mut state = self.inner.state();
        if state.shut_down {
            return Ok(());
        }
        let args = HelperArgs {
            url: app_url(&self.inner.hosts.register(namespace)),
            title: title.to_string(),
            home: PageHome::Own(parent),
        };
        state.close_window(namespace);
        self.launch(&mut state, namespace, &args)?;
        state.tell(namespace, HostToWindow::Visible { visible: true });
        state.tell(namespace, HostToWindow::Focus);
        Ok(())
    }

    pub fn focus(
        &self,
        namespace: &str,
    ) {
        self.inner.state().tell(namespace, HostToWindow::Focus);
    }

    fn launch(
        &self,
        state: &mut State,
        namespace: &str,
        args: &HelperArgs,
    ) -> Result<()> {
        let link = self.inner.launcher.launch(args)?;
        let generation = state.next_generation;
        state.next_generation += 1;
        let (deliveries, to_page) = unbounded_channel();
        let sockets = WsSession::new(
            self.inner.hosts.register(namespace),
            self.inner.hosts.clone(),
            self.inner.upstream.clone(),
            deliveries,
        );
        let pump = tokio::spawn(
            Pump {
                inner: Arc::downgrade(&self.inner),
                protocol: self.inner.protocol.clone(),
                sockets,
                to_page,
                log: self.inner.log.clone(),
                namespace: namespace.to_string(),
                generation,
                from_helper: link.from_helper,
                to_helper: link.to_helper.clone(),
            }
            .run(),
        );
        let window = Window {
            generation,
            to_helper: link.to_helper,
            pump,
            _guard: link.guard,
        };
        state.windows.insert(namespace.to_string(), window);
        if let Some(bounds) = state.bounds.get(namespace).copied() {
            state.tell(namespace, HostToWindow::Bounds(bounds));
        }
        Ok(())
    }

    pub fn hide(&self) {
        let mut state = self.inner.state();
        if let Some(window) = state
            .registry
            .visible()
            .and_then(|visible| state.windows.get(visible))
        {
            let _ = window
                .to_helper
                .send(HostToWindow::Visible { visible: false });
        }
        state.registry.hide();
    }

    pub fn set_covered(
        &self,
        covered: bool,
    ) {
        let mut state = self.inner.state();
        if state.covered == covered {
            return;
        }
        state.covered = covered;
        if let Some(window) = state
            .registry
            .visible()
            .and_then(|visible| state.windows.get(visible))
        {
            let _ = window
                .to_helper
                .send(HostToWindow::Visible { visible: !covered });
        }
    }

    pub fn set_bounds(
        &self,
        namespace: &str,
        bounds: PageBounds,
    ) {
        let mut state = self.inner.state();
        if state.bounds.get(namespace) == Some(&bounds) {
            return;
        }
        state.bounds.insert(namespace.to_owned(), bounds);
        if let Some(window) = state.windows.get(namespace) {
            let _ = window.to_helper.send(HostToWindow::Bounds(bounds));
        }
    }

    pub fn reload(
        &self,
        namespace: &str,
    ) {
        let mut state = self.inner.state();
        state.registry.reload(namespace);
        if let Some(window) = state.windows.get(namespace) {
            let _ = window.to_helper.send(HostToWindow::Reload);
        }
    }

    pub fn stop(
        &self,
        namespace: &str,
    ) -> bool {
        let mut state = self.inner.state();
        let was_open = state.registry.stop(namespace);
        state.close_window(namespace) || was_open
    }

    pub fn prune(
        &self,
        live: &HashSet<String>,
    ) {
        let mut state = self.inner.state();
        for dropped in state.registry.prune(live) {
            state.close_window(&dropped);
        }
    }

    pub fn open_apps(&self) -> Vec<String> {
        self.inner.state().registry.order().to_vec()
    }

    pub fn covered(&self) -> bool {
        self.inner.state().covered
    }

    pub fn visible(&self) -> Option<String> {
        self.inner.state().registry.visible().map(str::to_owned)
    }

    pub fn reload_key(
        &self,
        namespace: &str,
    ) -> u64 {
        self.inner.state().registry.reload_key(namespace)
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let state = self.inner.state();
        let reload_keys: serde_json::Map<String, serde_json::Value> = state
            .registry
            .order()
            .iter()
            .map(|ns| (ns.clone(), state.registry.reload_key(ns).into()))
            .collect();
        serde_json::json!({
            "open": state.registry.order(),
            "windows": state.windows.keys().collect::<Vec<_>>(),
            "visible": state.registry.visible(),
            "reloadKeys": reload_keys,
            "protocol": self.inner.log.snapshot(),
        })
    }

    pub fn shutdown(&self) {
        let mut state = self.inner.state();
        state.shut_down = true;
        let open: Vec<String> = state.windows.keys().cloned().collect();
        for namespace in open {
            state.close_window(&namespace);
            state.registry.stop(&namespace);
        }
    }
}
