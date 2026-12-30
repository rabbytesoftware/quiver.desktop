use std::result::Result;

use ::http::{Request, Response};

use super::StubMode;
use crate::remote::*;
use crate::transport::WsStream;
use crate::Error;

pub(super) struct StubTransport {
    pub(super) mode: StubMode,
}

impl StubTransport {
    pub(super) fn ok(body: &str) -> Self {
        Self {
            mode: StubMode::Status(200, body.into()),
        }
    }
    pub(super) fn not_found() -> Self {
        Self {
            mode: StubMode::Status(404, "".into()),
        }
    }
    pub(super) fn unreachable() -> Self {
        Self {
            mode: StubMode::Unreachable,
        }
    }
    pub(super) fn stalls() -> Self {
        Self {
            mode: StubMode::Stalls,
        }
    }
}

#[async_trait]
impl Transport for StubTransport {
    async fn request(
        &self,
        _req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        match &self.mode {
            StubMode::Status(status, body) => Response::builder()
                .status(*status)
                .body(body.clone().into_bytes())
                .map_err(|e| Error::Protocol(e.to_string())),
            StubMode::Unreachable => Err(Error::Connect("connection refused".into())),
            StubMode::BadCertificate(port) => Err(Error::Tls {
                host: "127.0.0.1".into(),
                port: *port,
                reason: "refused".into(),
            }),
            StubMode::Stalls => std::future::pending().await,
        }
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream, Error> {
        Err(Error::Protocol("not supported by StubTransport".into()))
    }
}
