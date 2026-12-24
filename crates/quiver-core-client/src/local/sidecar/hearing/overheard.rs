use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use ::http::{Request, Response};
use async_trait::async_trait;

use super::reply::Reply;
use crate::local::sidecar::core_slot::CoreSlot;
use crate::local::sidecar::known_phase::KnownPhase;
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

    pub async fn ask(
        &self,
        method: &str,
        path: &str,
        within: Duration,
    ) -> Reply {
        let asked = self.those_held();
        let reply = Reply::to(method, path, within, &*self.transport).await;
        asked.iter().for_each(|core| core.hear(reply));
        reply
    }

    async fn hear<T>(
        &self,
        question: impl Future<Output = Result<T>> + Send,
    ) -> Result<T> {
        let asked = self.those_held();
        let answer = question.await;
        let reply = answer
            .as_ref()
            .map_or_else(Reply::of_error, |_| Reply::Good);
        asked.iter().for_each(|core| core.hear(reply));
        answer
    }

    fn those_held(&self) -> Vec<KnownPhase> {
        let cores = self.cores.iter();
        cores.filter_map(CoreSlot::known_phase).collect()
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

#[cfg(test)]
mod tests;
