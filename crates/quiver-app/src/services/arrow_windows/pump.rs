use std::future::Future;
use std::sync::{Arc, Weak};

use quiver_arrow_host::{HostToWindow, ProtocolRequest, ProtocolService, WindowToHost, WsSession};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;
use tokio::task::JoinSet;

use super::inner::Inner;
use super::last_words::LastWords;
use super::recorder::ProtocolLog;
use super::WindowEvent;

pub(super) struct Pump {
    pub inner: Weak<Inner>,
    pub protocol: ProtocolService,
    pub sockets: WsSession,
    pub deliveries: UnboundedReceiver<String>,
    pub log: Arc<ProtocolLog>,
    pub namespace: String,
    pub generation: u64,
    pub from_page: UnboundedReceiver<WindowToHost>,
    pub to_page: UnboundedSender<HostToWindow>,
    pub closed: oneshot::Receiver<()>,
}

impl Pump {
    pub async fn run(mut self) {
        let mut answering = JoinSet::new();
        let ended = loop {
            let ended = tokio::select! {
                message = self.from_page.recv() => self.hear(message, &mut answering),
                Some(json) = self.deliveries.recv() => self.deliver(json),
                _ = &mut self.closed => break None,
            };
            if ended.is_some() {
                break ended;
            }
        };
        drop(answering);
        if let Some((inner, ended)) = self.inner.upgrade().zip(ended) {
            inner.window_gone(&self.namespace, self.generation, ended);
        }
        self.into_last_words().hear().await;
    }

    fn into_last_words(self) -> LastWords {
        LastWords {
            inner: self.inner,
            namespace: self.namespace,
            from_page: self.from_page,
        }
    }

    fn hear(
        &mut self,
        message: Option<WindowToHost>,
        answering: &mut JoinSet<()>,
    ) -> Option<WindowEvent> {
        match message {
            Some(WindowToHost::Ready) => {
                log::debug!("arrow page for {} is ready", self.namespace);
            }
            Some(WindowToHost::Shim { json }) => self.sockets.handle(&json),
            Some(WindowToHost::ProtocolRequest(request)) => {
                answering.spawn(self.answer(request));
            }
            Some(WindowToHost::NotSaved { name }) => self.tell_not_saved(name),
            Some(WindowToHost::Failed) => return Some(self.failed()),
            Some(WindowToHost::Closed) | None => return Some(self.closed()),
        }
        None
    }

    fn deliver(
        &self,
        json: String,
    ) -> Option<WindowEvent> {
        self.to_page.send(HostToWindow::Deliver { json }).ok();
        None
    }

    fn answer(
        &self,
        request: ProtocolRequest,
    ) -> impl Future<Output = ()> {
        let (protocol, to_page) = (self.protocol.clone(), self.to_page.clone());
        let (log, namespace) = (self.log.clone(), self.namespace.clone());
        async move {
            let response = protocol.answer(request.clone()).await;
            log.record(&namespace, &request, &response);
            to_page.send(HostToWindow::ProtocolResponse(response)).ok();
        }
    }

    fn tell_not_saved(
        &self,
        name: String,
    ) {
        if let Some(inner) = self.inner.upgrade() {
            inner.state().emit(WindowEvent::NotSaved {
                namespace: self.namespace.clone(),
                name,
            });
        }
    }

    fn failed(&self) -> WindowEvent {
        WindowEvent::Failed {
            namespace: self.namespace.clone(),
        }
    }

    fn closed(&self) -> WindowEvent {
        WindowEvent::Closed {
            namespace: self.namespace.clone(),
        }
    }
}
