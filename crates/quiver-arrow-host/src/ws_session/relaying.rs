use std::ops::ControlFlow;

use serde_json::{json, Value};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::to_page;
use super::to_socket::ToSocket;
use crate::upstream::WsRelay;

const CLOSED_AS_ASKED: u16 = 1000;
const GONE: u16 = 1006;

pub(super) struct Relaying {
    pub id: String,
    pub relay: Box<dyn WsRelay>,
    pub out: UnboundedSender<String>,
}

impl Relaying {
    pub async fn run(
        mut self,
        mut inbox: UnboundedReceiver<ToSocket>,
    ) {
        self.tell("ws-open", json!({}));
        let mut next = ControlFlow::Continue(());
        while next.is_continue() {
            next = tokio::select! {
                frame = self.relay.recv() => self.hear_core(frame),
                command = inbox.recv() => self.hear_page(command).await,
            };
        }
    }

    fn hear_core(
        &self,
        frame: Option<String>,
    ) -> ControlFlow<()> {
        let Some(text) = frame else {
            self.tell("ws-close", json!({"code": GONE}));
            return ControlFlow::Break(());
        };
        self.tell("ws-message", json!({"data": text}));
        ControlFlow::Continue(())
    }

    async fn hear_page(
        &mut self,
        command: Option<ToSocket>,
    ) -> ControlFlow<()> {
        let Some(ToSocket::Send(text)) = command else {
            self.relay.close().await;
            self.tell("ws-close", json!({"code": CLOSED_AS_ASKED}));
            return ControlFlow::Break(());
        };
        if self.relay.send(text).await.is_err() {
            self.tell("ws-error", json!({}));
        }
        ControlFlow::Continue(())
    }

    fn tell(
        &self,
        kind: &str,
        more: Value,
    ) {
        let _ = self.out.send(to_page(kind, &self.id, more));
    }
}
