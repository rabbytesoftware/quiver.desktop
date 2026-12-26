mod async_read_write;
pub mod http;
#[cfg(windows)]
pub mod pipe;
mod stream;
mod stream_response;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
#[cfg(unix)]
pub mod unix;

use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::mpsc;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::Error;
use ::http::{Request, Response};

pub use async_read_write::AsyncReadWrite;
pub use stream_response::StreamResponse;

pub type WsStream = WebSocketStream<MaybeTlsStream<Box<dyn AsyncReadWrite>>>;
pub const ANSWER_LIMIT: Duration = Duration::from_secs(300);
pub(crate) const STREAM_BUFFER: usize = 16;

#[async_trait]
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
