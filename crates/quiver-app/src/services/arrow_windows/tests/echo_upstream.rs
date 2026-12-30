use async_trait::async_trait;
use quiver_arrow_host::{ArrowRequest, ArrowResponse, ArrowUpstream, WsRelay};

pub(super) struct EchoUpstream;

#[async_trait]
impl ArrowUpstream for EchoUpstream {
    async fn request(
        &self,
        req: ArrowRequest,
    ) -> quiver_arrow_host::Result<ArrowResponse> {
        Ok(ArrowResponse::new(200, req.uri.into_bytes()))
    }

    async fn open_ws(
        &self,
        _: &str,
    ) -> quiver_arrow_host::Result<Box<dyn WsRelay>> {
        Err(quiver_arrow_host::Error::Upstream("unused".into()))
    }
}
