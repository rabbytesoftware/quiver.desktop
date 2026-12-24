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

#[cfg(test)]
mod tests {
    use std::future::pending;

    use async_trait::async_trait;
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;
    use crate::{Error, Result};

    struct Broken {
        is_closed: bool,
    }

    #[async_trait]
    impl WsRelay for Broken {
        async fn send(
            &mut self,
            _text: String,
        ) -> Result<()> {
            Err(Error::Upstream("broken".into()))
        }

        async fn recv(&mut self) -> Option<String> {
            match self.is_closed {
                true => None,
                false => pending().await,
            }
        }

        async fn close(&mut self) {}
    }

    async fn told_over(
        relay: Broken,
        commands: Vec<ToSocket>,
    ) -> Vec<Value> {
        let (out, mut told) = unbounded_channel();
        let (command, inbox) = unbounded_channel();
        for each in commands {
            command.send(each).ok().unwrap();
        }
        let relaying = Relaying {
            id: "a".into(),
            relay: Box::new(relay),
            out,
        };
        relaying.run(inbox).await;
        let mut messages = Vec::new();
        while let Some(line) = told.recv().await {
            messages.push(serde_json::from_str(&line).unwrap());
        }
        messages
    }

    fn message(
        kind: &str,
        more: Value,
    ) -> Value {
        serde_json::from_str(&to_page(kind, "a", more)).unwrap()
    }

    #[tokio::test]
    async fn a_socket_that_core_closes_is_closed_abnormally_for_the_page() {
        let told = told_over(Broken { is_closed: true }, Vec::new()).await;
        let wanted = [
            message("ws-open", json!({})),
            message("ws-close", json!({"code": 1006})),
        ];
        assert_eq!(told, wanted);
    }

    #[tokio::test]
    async fn a_frame_that_cannot_be_sent_is_an_error_and_the_socket_stays() {
        let commands = vec![ToSocket::Send("lost".into()), ToSocket::Close];
        let told = told_over(Broken { is_closed: false }, commands).await;
        let wanted = [
            message("ws-open", json!({})),
            message("ws-error", json!({})),
            message("ws-close", json!({"code": 1000})),
        ];
        assert_eq!(told, wanted);
    }
}
