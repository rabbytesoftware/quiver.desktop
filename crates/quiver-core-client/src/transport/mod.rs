use std::time::Duration;

use ::http::{Request, Response};
use async_trait::async_trait;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::Error;

pub trait AsyncReadWrite: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> AsyncReadWrite for T {}

pub type WsStream = WebSocketStream<MaybeTlsStream<Box<dyn AsyncReadWrite>>>;

pub const ANSWER_LIMIT: Duration = Duration::from_secs(300);
pub(crate) const STREAM_BUFFER: usize = 16;

pub struct StreamResponse {
    pub status: u16,
    pub chunks: mpsc::Receiver<Result<Vec<u8>, Error>>,
}

#[async_trait]
#[allow(clippy::double_must_use)]
pub trait Transport: Send + Sync {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error>;

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream, Error>;

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        _deadline: Duration,
    ) -> Result<StreamResponse, Error> {
        Ok(whole_as_stream(self.request(req).await?))
    }
}

fn whole_as_stream(resp: Response<Vec<u8>>) -> StreamResponse {
    let (parts, body) = resp.into_parts();
    let (tx, rx) = mpsc::channel(1);
    if !body.is_empty() {
        let _ = tx.try_send(Ok(body));
    }
    StreamResponse {
        status: parts.status.as_u16(),
        chunks: rx,
    }
}

pub mod http;
#[cfg(windows)]
pub mod pipe;
mod stream;
#[cfg(unix)]
pub mod unix;

#[cfg(test)]
pub(crate) mod testing;

#[cfg(test)]
mod tests;
