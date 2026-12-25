use async_trait::async_trait;

use crate::message::{ArrowRequest, ArrowResponse};
use crate::Result;

#[async_trait]
pub trait ArrowUpstream: Send + Sync {
    async fn request(
        &self,
        req: ArrowRequest,
    ) -> Result<ArrowResponse>;

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<Box<dyn WsRelay>>;
}

#[async_trait]
pub trait WsRelay: Send {
    async fn send(
        &mut self,
        text: String,
    ) -> Result<()>;
    async fn recv(&mut self) -> Option<String>;
    async fn close(&mut self);
}
