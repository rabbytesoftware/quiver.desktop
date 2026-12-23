use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::mpsc;

use super::{CloseInfo, CoreStream, StreamEvent};

#[derive(Clone)]
pub struct FakeStreamHandle {
    tx: mpsc::UnboundedSender<StreamEvent>,
}

impl FakeStreamHandle {
    pub(super) fn new(tx: mpsc::UnboundedSender<StreamEvent>) -> Self {
        Self { tx }
    }

    pub fn send_text(
        &self,
        text: impl Into<String>,
    ) {
        let _ = self.tx.send(StreamEvent::Message(text.into()));
    }

    pub fn send_json(
        &self,
        value: Value,
    ) {
        self.send_text(value.to_string());
    }

    pub fn close(
        &self,
        info: Option<(u16, &str)>,
    ) {
        let info = info.map(|(code, reason)| CloseInfo {
            code,
            reason: reason.into(),
        });
        let _ = self.tx.send(StreamEvent::Closed(info));
    }

    pub fn is_dropped(&self) -> bool {
        self.tx.is_closed()
    }
}

pub(super) struct FakeStream {
    rx: mpsc::UnboundedReceiver<StreamEvent>,
}

impl FakeStream {
    pub(super) fn new(rx: mpsc::UnboundedReceiver<StreamEvent>) -> Self {
        Self { rx }
    }
}

#[async_trait]
impl CoreStream for FakeStream {
    async fn next(&mut self) -> StreamEvent {
        self.rx.recv().await.unwrap_or(StreamEvent::Closed(None))
    }
}
