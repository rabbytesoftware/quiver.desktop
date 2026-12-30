use async_trait::async_trait;

use super::WsRelay;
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
