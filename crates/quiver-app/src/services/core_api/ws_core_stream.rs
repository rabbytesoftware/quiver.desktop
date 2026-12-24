use async_trait::async_trait;
use futures_util::StreamExt;
use quiver_core_client::transport::WsStream;
use quiver_state::core_api::{CloseInfo, CoreStream, StreamEvent};
use tokio_tungstenite::tungstenite::Message;

pub(super) struct WsCoreStream {
    socket: Option<WsStream>,
}

impl WsCoreStream {
    pub(super) fn new(socket: WsStream) -> Self {
        Self {
            socket: Some(socket),
        }
    }
}

#[async_trait]
impl CoreStream for WsCoreStream {
    async fn next(&mut self) -> StreamEvent {
        let mut close_info = None;
        while let Some(socket) = self.socket.as_mut() {
            match socket.next().await {
                Some(Ok(Message::Text(text))) => return StreamEvent::Message(text),
                Some(Ok(Message::Close(frame))) => {
                    close_info = frame.map(|f| CloseInfo {
                        code: u16::from(f.code),
                        reason: f.reason.to_string(),
                    });
                }
                Some(Ok(_)) => {}
                Some(Err(_)) | None => self.socket = None,
            }
        }
        StreamEvent::Closed(close_info)
    }
}
