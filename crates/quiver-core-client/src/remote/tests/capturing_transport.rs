use std::result::Result;

use ::http::{Request, Response};

use crate::remote::*;
use crate::transport::WsStream;
use crate::Error;

pub(super) struct CapturingTransport {
    pub(super) captured: std::sync::Mutex<Option<Request<Vec<u8>>>>,
}

impl CapturingTransport {
    pub(super) fn new() -> Self {
        Self {
            captured: std::sync::Mutex::new(None),
        }
    }
}

#[async_trait]
impl Transport for CapturingTransport {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        *self.captured.lock().unwrap() = Some(req);
        Response::builder()
            .status(201)
            .body(br#"{"success":true,"data":{"token":"tok"}}"#.to_vec())
            .map_err(|e| Error::Protocol(e.to_string()))
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream, Error> {
        Err(Error::Protocol(
            "not supported by CapturingTransport".into(),
        ))
    }
}
