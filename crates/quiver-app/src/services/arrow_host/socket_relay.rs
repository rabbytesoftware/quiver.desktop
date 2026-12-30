use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use quiver_arrow_host::{Error, Result, WsRelay};
use quiver_core_client::transport::WsStream;
use tokio_tungstenite::tungstenite::Message;

pub(super) struct SocketRelay {
    pub(super) socket: WsStream,
}

#[async_trait]
impl WsRelay for SocketRelay {
    async fn send(
        &mut self,
        text: String,
    ) -> Result<()> {
        self.socket
            .send(Message::Text(text))
            .await
            .map_err(|e| Error::Upstream(e.to_string()))
    }

    async fn recv(&mut self) -> Option<String> {
        loop {
            match self.socket.next().await {
                Some(Ok(Message::Text(text))) => return Some(text),
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return None,
                Some(Ok(_)) => {}
            }
        }
    }

    async fn close(&mut self) {
        let _ = self.socket.close(None).await;
    }
}
