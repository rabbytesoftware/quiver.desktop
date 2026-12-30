use async_trait::async_trait;
use http::Request;
use http::Response;
use tokio::sync::mpsc;

use crate::console::tests::*;
use crate::transport::{StreamResponse, Transport, WsStream};

pub(super) struct Endless;

#[async_trait]
impl Transport for Endless {
    async fn request(
        &self,
        _r: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        unreachable!()
    }
    async fn open_ws(
        &self,
        _p: &str,
    ) -> Result<WsStream, Error> {
        unreachable!()
    }
    async fn request_stream(
        &self,
        _r: Request<Vec<u8>>,
        _d: Duration,
    ) -> Result<StreamResponse, Error> {
        let (tx, rx) = mpsc::channel(1);
        tokio::spawn(async move {
            let _tx = tx;
            std::future::pending::<()>().await;
        });
        Ok(StreamResponse {
            status: 200,
            chunks: rx,
        })
    }
}
