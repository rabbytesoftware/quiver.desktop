use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use ::http::{Request, Response};
use async_trait::async_trait;

use super::listener::Listener;
use crate::local::sidecar::core_slot::CoreSlot;
use crate::transport::{StreamResponse, Transport, WsStream};
use crate::Result;

pub(in crate::local::sidecar) struct Overheard {
    transport: Arc<dyn Transport>,
    cores: [CoreSlot; 2],
}

impl Overheard {
    pub fn by(
        cores: [CoreSlot; 2],
        transport: Arc<dyn Transport>,
    ) -> Self {
        Self { transport, cores }
    }

    async fn hear<T>(
        &self,
        asked: impl Future<Output = Result<T>> + Send,
    ) -> Result<T> {
        let listener = Listener::beside(&self.cores);
        let answer = asked.await;
        listener.hears(&answer);
        answer
    }
}

#[async_trait]
impl Transport for Overheard {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        self.hear(self.transport.request(req)).await
    }

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream> {
        self.hear(self.transport.open_ws(path)).await
    }

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        deadline: Duration,
    ) -> Result<StreamResponse> {
        self.hear(self.transport.request_stream(req, deadline))
            .await
    }
}
