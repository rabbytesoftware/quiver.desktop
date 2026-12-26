use async_trait::async_trait;
use http::Request;
use http::Response;

use crate::console::tests::*;
use crate::transport::{Transport, WsStream};

pub(super) struct Dead;

#[async_trait]
impl Transport for Dead {
    async fn request(
        &self,
        _r: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        Err(Error::Connect("no socket".into()))
    }
    async fn open_ws(
        &self,
        _p: &str,
    ) -> Result<WsStream, Error> {
        Err(Error::Connect("no socket".into()))
    }
}
