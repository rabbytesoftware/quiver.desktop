use std::time::Duration;

use ::http::{Request, Response};
use async_trait::async_trait;
use tokio::sync::Notify;

use crate::transport::{StreamResponse, Transport, WsStream};
use crate::{Error, Result};

#[derive(Default)]
pub struct SlowTransport {
    pub answers: Notify,
}

#[async_trait]
impl Transport for SlowTransport {
    async fn request(
        &self,
        _asked: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        self.answers.notified().await;
        Ok(Response::new(Vec::new()))
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream> {
        Err(Error::Protocol("no stream".into()))
    }

    async fn request_stream(
        &self,
        _asked: Request<Vec<u8>>,
        _deadline: Duration,
    ) -> Result<StreamResponse> {
        Err(Error::Connect("refused".into()))
    }
}
