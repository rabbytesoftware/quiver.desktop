use async_trait::async_trait;

use crate::Result;

#[async_trait]
pub trait WsRelay: Send {
    async fn send(
        &mut self,
        text: String,
    ) -> Result<()>;
    async fn recv(&mut self) -> Option<String>;
    async fn close(&mut self);
}
