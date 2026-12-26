mod embedded;
mod heard;
mod inner;
mod last_words;
mod launcher;
mod page_args;
mod page_channels;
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
use tokio::sync::oneshot;

pub use embedded::{EmbeddedPages, PageLook, PagesGone, ParentHandle};
pub use launcher::PageLauncher;
pub use page_args::PageArgs;
pub use page_channels::PageChannels;
pub use window_event::WindowEvent;

use inner::Inner;
use pump::Pump;
use state::State;
use window::Window;

use crate::e2e_bridge::state_changed;
use crate::services::Result;

#[derive(Clone)]
pub struct ArrowWindows {
    inner: Arc<Inner>,
}

impl ArrowWindows {
    pub fn new(
        launcher: Arc<dyn PageLauncher>,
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
        connection: &str,
        namespace: &str,
        title: &str,
        parent: ParentHandle,
    ) -> Result<()> {
        let mut state = self.inner.state();
        if state.shut_down {
            return Ok(());
        }
        let host = self.inner.hosts.register(connection, namespace);
        let args = PageArgs {
            url: app_url(&host),
            title: title.to_string(),
            parent,
        };
        state.close_window(namespace);
        self.launch(&mut state, namespace, host, &args)?;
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
        host: String,
        args: &PageArgs,
    ) -> Result<()> {
        let link = self.inner.launcher.launch(args)?;
        let generation = state.next_generation;
        state.next_generation += 1;
        let (deliver, deliveries) = unbounded_channel();
        let answers = self.inner.protocol.answers_of_page(host.clone());
        let sockets = WsSession::new(
            host,
            self.inner.hosts.clone(),
            self.inner.upstream.clone(),
            deliver,
        );
        let (open, closed) = oneshot::channel();
        tokio::spawn(
            Pump {
                inner: Arc::downgrade(&self.inner),
                protocol: self.inner.protocol.clone(),
                sockets,
                deliveries,
                log: self.inner.log.clone(),
                namespace: namespace.to_string(),
                generation,
                from_page: link.from_page,
                to_page: link.to_page.clone(),
                closed,
            }
            .run(),
        );
        let window = Window {
            generation,
            to_page: link.to_page,
            _answers: answers,
            _open: open,
            _guard: link.guard,
        };
        state.windows.insert(namespace.to_string(), window);
        state_changed();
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
