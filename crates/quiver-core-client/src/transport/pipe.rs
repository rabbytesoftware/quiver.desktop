use std::io;
use std::time::Duration;

use ::http::{Request, Response};
use async_trait::async_trait;
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};

use super::stream::{open_ws_over, request_over, request_stream_over};
use super::{Error, StreamResponse, Transport, WsStream};
const ERROR_PIPE_BUSY: i32 = 231;
const BUSY_RETRY: Duration = Duration::from_millis(25);
const BUSY_ATTEMPTS: u32 = 40;
pub fn pipe_path(name: &str) -> String {
    format!(r"\\.\pipe\{name}")
}

pub struct PipeTransport {
    path: String,
}

impl PipeTransport {
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            path: pipe_path(name.as_ref()),
        }
    }

    async fn connect(&self) -> Result<NamedPipeClient, Error> {
        for _ in 0..BUSY_ATTEMPTS {
            match self.open() {
                Err(Error::Busy(_)) => tokio::time::sleep(BUSY_RETRY).await,
                opened => return opened,
            }
        }
        self.open()
    }

    fn open(&self) -> Result<NamedPipeClient, Error> {
        let opened = ClientOptions::new().open(&self.path);
        opened.map_err(|error| failure_of(&error))
    }
}

fn failure_of(error: &io::Error) -> Error {
    match error.raw_os_error() {
        Some(ERROR_PIPE_BUSY) => Error::Busy(error.to_string()),
        _ => Error::Connect(error.to_string()),
    }
}

#[async_trait]
impl Transport for PipeTransport {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        request_over(self.connect().await?, req).await
    }

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream, Error> {
        open_ws_over(self.connect().await?, path).await
    }

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        deadline: Duration,
    ) -> Result<StreamResponse, Error> {
        request_stream_over(self.connect().await?, req, deadline).await
    }
}

#[cfg(test)]
mod tests;
