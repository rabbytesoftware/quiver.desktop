mod embedded;
mod helper_args;
mod helper_link;
mod inner;
mod launcher;
mod pump;
mod recorder;
mod state;
#[cfg(test)]
mod tests;
mod window;
mod window_event;

use std::sync::{Arc, Mutex};

use quiver_arrow_host::{
    app_url, ArrowHosts, ArrowUpstream, HostToWindow, PageBounds, ProtocolService, WsSession,
};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

pub(crate) use embedded::Arrival;
pub use embedded::{EmbeddedPages, PageLook, ParentHandle};
pub use helper_args::HelperArgs;
pub use helper_link::HelperLink;
pub use launcher::HelperLauncher;
pub use window_event::WindowEvent;

use inner::Inner;
use pump::Pump;
use state::State;
use window::Window;

use crate::services::Result;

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
            parent,
        };
        state.close_window(namespace);
        self.launch(&mut state, namespace, &args)?;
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
        let host = self.inner.hosts.register(namespace);
        let answers = self.inner.protocol.answers_of_page(host.clone());
        let sockets = WsSession::new(
            host,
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
            _answers: answers,
            pump,
            _guard: link.guard,
        };
        state.windows.insert(namespace.to_string(), window);
        if let Some(bounds) = state.bounds.get(namespace).copied() {
            state.tell(namespace, HostToWindow::Bounds(bounds));
        }
        Ok(())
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
        state.tell(namespace, HostToWindow::Bounds(bounds));
    }

    pub fn reload(
        &self,
        namespace: &str,
    ) {
        self.inner.state().tell(namespace, HostToWindow::Reload);
    }

    pub fn stop(
        &self,
        namespace: &str,
    ) {
        let mut state = self.inner.state();
        state.bounds.remove(namespace);
        state.close_window(namespace);
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let state = self.inner.state();
        let mut open: Vec<&String> = state.windows.keys().collect();
        open.sort_unstable();
        serde_json::json!({
            "open": open,
            "protocol": self.inner.log.snapshot(),
        })
    }

    pub fn shutdown(&self) {
        let mut state = self.inner.state();
        state.shut_down = true;
        let open: Vec<String> = state.windows.keys().cloned().collect();
        for namespace in open {
            state.close_window(&namespace);
        }
    }
}
