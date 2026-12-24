use std::future::Future;
use std::sync::{Arc, Weak};

use quiver_arrow_host::{HostToWindow, ProtocolRequest, ProtocolService, WindowToHost, WsSession};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::task::JoinSet;

use super::inner::Inner;
use super::recorder::ProtocolLog;
use super::WindowEvent;

pub(super) struct Pump {
    pub inner: Weak<Inner>,
    pub protocol: ProtocolService,
    pub sockets: WsSession,
    pub to_page: UnboundedReceiver<String>,
    pub log: Arc<ProtocolLog>,
    pub namespace: String,
    pub generation: u64,
    pub from_helper: UnboundedReceiver<WindowToHost>,
    pub to_helper: UnboundedSender<HostToWindow>,
}

impl Pump {
    pub async fn run(mut self) {
        let mut answering = JoinSet::new();
        let ended = loop {
            let ended = tokio::select! {
                message = self.from_helper.recv() => self.hear(message, &mut answering),
                Some(json) = self.to_page.recv() => self.deliver(json),
            };
            if let Some(ended) = ended {
                break ended;
            }
        };
        if let Some(inner) = self.inner.upgrade() {
            inner.window_gone(self.generation, ended);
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
            Some(WindowToHost::Failed) => return Some(self.failed()),
            Some(WindowToHost::Closed) | None => return Some(self.closed()),
        }
        None
    }

    fn deliver(
        &self,
        json: String,
    ) -> Option<WindowEvent> {
        self.to_helper.send(HostToWindow::Deliver { json }).ok();
        None
    }

    fn answer(
        &self,
        request: ProtocolRequest,
    ) -> impl Future<Output = ()> {
        let (protocol, to_helper) = (self.protocol.clone(), self.to_helper.clone());
        let (log, namespace) = (self.log.clone(), self.namespace.clone());
        async move {
            let response = protocol.answer(request.clone()).await;
            log.record(&namespace, &request, &response);
            to_helper
                .send(HostToWindow::ProtocolResponse(response))
                .ok();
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
