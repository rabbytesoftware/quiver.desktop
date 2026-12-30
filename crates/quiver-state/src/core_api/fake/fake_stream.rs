use async_trait::async_trait;
use tokio::sync::mpsc;

use crate::core_api::{CoreStream, StreamEvent};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::{CloseInfo, FakeStreamHandle};

    #[tokio::test]
    async fn streams_are_driven_by_the_test() {
        let (tx, rx) = mpsc::unbounded_channel();
        let handle = FakeStreamHandle::new(tx);
        let mut stream = FakeStream::new(rx);
        handle.send_text("hi");
        handle.close(Some((1000, "completed")));
        assert_eq!(stream.next().await, StreamEvent::Message("hi".into()));
        assert_eq!(
            stream.next().await,
            StreamEvent::Closed(Some(CloseInfo {
                code: 1000,
                reason: "completed".into()
            }))
        );
    }
}
