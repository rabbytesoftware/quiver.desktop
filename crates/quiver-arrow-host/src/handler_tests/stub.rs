use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use crate::upstream::{ArrowUpstream, WsRelay};
use crate::{ArrowRequest, ArrowResponse, Error, Result};

pub(super) struct Stub {
    reply: ArrowResponse,
    seen: Mutex<Vec<ArrowRequest>>,
}

impl Stub {
    pub fn new(reply: ArrowResponse) -> Arc<Self> {
        Arc::new(Self {
            reply,
            seen: Mutex::new(Vec::new()),
        })
    }
    pub fn last(&self) -> ArrowRequest {
        self.seen
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("a request")
    }
    pub fn calls(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

#[async_trait]
impl ArrowUpstream for Stub {
    async fn request(
        &self,
        req: ArrowRequest,
    ) -> Result<ArrowResponse> {
        self.seen.lock().unwrap().push(req);
        Ok(self.reply.clone())
    }
    async fn open_ws(
        &self,
        _: &str,
    ) -> Result<Box<dyn WsRelay>> {
        Err(Error::Upstream("not used".into()))
    }
}
