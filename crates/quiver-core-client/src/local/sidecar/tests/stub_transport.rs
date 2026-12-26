use std::result::Result;

use ::http::{Request, Response};

use super::Peer;
use crate::local::sidecar::*;
use crate::transport::WsStream;
use crate::Error;

pub(super) struct StubTransport(pub(super) Peer);

#[async_trait::async_trait]
impl Transport for StubTransport {
    async fn request(
        &self,
        _req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        match self.0 {
            Peer::Healthy => Ok(Response::builder()
                .status(200)
                .body(br#"{"status":"ok"}"#.to_vec())
                .unwrap()),
            Peer::AStranger => Ok(Response::builder().status(404).body(Vec::new()).unwrap()),
            Peer::Absent => Err(Error::Connect("connection refused".into())),
            Peer::Hung => std::future::pending().await,
        }
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream, Error> {
        unreachable!("the health probe never opens a WebSocket")
    }
}
