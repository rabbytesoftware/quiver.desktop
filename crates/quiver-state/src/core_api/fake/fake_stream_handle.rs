use serde_json::Value;
use tokio::sync::mpsc;

use crate::core_api::{CloseInfo, StreamEvent};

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

    pub async fn dropped(&self) {
        self.tx.closed().await;
    }

    pub fn is_dropped(&self) -> bool {
        self.tx.is_closed()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn what_is_sent_arrives_in_order() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let handle = FakeStreamHandle::new(tx);
        handle.send_text("hi");
        handle.send_json(json!({"event": "queue"}));
        handle.close(None);
        assert_eq!(rx.try_recv(), Ok(StreamEvent::Message("hi".into())));
        assert_eq!(
            rx.try_recv(),
            Ok(StreamEvent::Message(r#"{"event":"queue"}"#.into()))
        );
        assert_eq!(rx.try_recv(), Ok(StreamEvent::Closed(None)));
    }

    #[test]
    fn a_handle_knows_when_its_stream_is_dropped() {
        let (tx, rx) = mpsc::unbounded_channel();
        let handle = FakeStreamHandle::new(tx);
        assert!(!handle.is_dropped());
        drop(rx);
        assert!(handle.is_dropped());
    }
}
