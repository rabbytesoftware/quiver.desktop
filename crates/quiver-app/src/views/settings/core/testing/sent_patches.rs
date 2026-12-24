use std::sync::Arc;

use quiver_state::transport::api::RawFetch;
use serde_json::Value;
use tokio::sync::mpsc;

use super::takes_patches::TakesPatches;

pub struct SentPatches {
    tell: mpsc::UnboundedSender<Value>,
    told: mpsc::UnboundedReceiver<Value>,
}

impl Default for SentPatches {
    fn default() -> Self {
        let (tell, told) = mpsc::unbounded_channel();
        Self { tell, told }
    }
}

impl SentPatches {
    pub fn answering(&self) -> Arc<dyn RawFetch> {
        Arc::new(TakesPatches(self.tell.clone()))
    }

    pub async fn next(&mut self) -> Value {
        self.told.recv().await.unwrap()
    }

    pub async fn all(self) -> Vec<Value> {
        let Self { tell, mut told } = self;
        drop(tell);
        let mut sent = Vec::new();
        while let Some(patch) = told.recv().await {
            sent.push(patch);
        }
        sent
    }
}
