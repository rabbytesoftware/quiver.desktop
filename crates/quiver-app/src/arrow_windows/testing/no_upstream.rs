use async_trait::async_trait;
use quiver_arrow_host::{ArrowRequest, ArrowResponse, ArrowUpstream, Error, Result, WsRelay};

pub struct NoUpstream;

#[async_trait]
impl ArrowUpstream for NoUpstream {
    async fn request(
        &self,
        _: ArrowRequest,
    ) -> Result<ArrowResponse> {
        Err(Error::Upstream("unused".into()))
    }

    async fn open_ws(
        &self,
        _: &str,
    ) -> Result<Box<dyn WsRelay>> {
        Err(Error::Upstream("unused".into()))
    }
}
