use std::result::Result;
use std::sync::Mutex as StdMutex;
use std::time::Duration;

use ::http::{Request, Response};
use async_trait::async_trait;
use tokio::sync::mpsc;

use crate::transport::{StreamResponse, WsStream};
use crate::{Error, Transport};

pub(super) struct Scripted {
    status: u16,
    chunks: Vec<Result<Vec<u8>, Error>>,
    pub(super) seen: StdMutex<Option<(String, String, Vec<u8>)>>,
}

impl Scripted {
    pub(super) fn new(
        status: u16,
        chunks: Vec<Result<Vec<u8>, Error>>,
    ) -> Self {
        Self {
            status,
            chunks,
            seen: StdMutex::new(None),
        }
    }
}

#[async_trait]
impl Transport for Scripted {
    async fn request(
        &self,
        _req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        unreachable!("exec streams")
    }
    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream, Error> {
        unreachable!()
    }
    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        _deadline: Duration,
    ) -> Result<StreamResponse, Error> {
        *self.seen.lock().unwrap() = Some((
            req.method().to_string(),
            req.uri().path().to_string(),
            req.body().clone(),
        ));
        let (tx, rx) = mpsc::channel(32);
        for c in &self.chunks {
            let item = match c {
                Ok(b) => Ok(b.clone()),
                Err(e) => Err(Error::Protocol(e.to_string())),
            };
            tx.try_send(item).unwrap();
        }
        Ok(StreamResponse {
            status: self.status,
            chunks: rx,
        })
    }
}
