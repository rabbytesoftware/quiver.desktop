use std::future::Future;
use std::sync::{Arc, Weak};

use quiver_arrow_host::{HostToWindow, ProtocolRequest, ProtocolService, WindowToHost, WsSession};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;
use tokio::task::JoinSet;

use super::heard::Heard;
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
            let heard = tokio::select! {
                biased;
                _ = &mut self.closed => break None,
                heard = next(&mut self.from_page, &mut self.deliveries) => heard,
            };
            let ended = match heard {
                Heard::FromPage(message) => self.hear(message, &mut answering),
                Heard::Delivery(json) => self.deliver(json),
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
            Some(WindowToHost::Closed | WindowToHost::Gone) | None => return Some(self.closed()),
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
        name: Option<String>,
    ) {
        if let Some(inner) = self.inner.upgrade() {
            inner.not_saved(&self.namespace, name);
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

async fn next(
    from_page: &mut UnboundedReceiver<WindowToHost>,
    deliveries: &mut UnboundedReceiver<String>,
) -> Heard {
    tokio::select! {
        message = from_page.recv() => Heard::FromPage(message),
        Some(json) = deliveries.recv() => Heard::Delivery(json),
    }
}
