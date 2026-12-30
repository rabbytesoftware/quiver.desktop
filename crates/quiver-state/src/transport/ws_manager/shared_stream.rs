use std::sync::Arc;

use serde_json::Value;
use tokio::sync::oneshot;

use super::channels::Channels;
use super::reconnect_sentinel;
use crate::core_api::{ApiError, CoreApi, CoreStream, StreamEvent};
use crate::transport::backoff::Backoff;

pub(super) struct SharedStream {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) channels: Channels,
    pub(super) endpoint: String,
    pub(super) channel: u64,
}

impl SharedStream {
    pub(super) async fn run_until(
        self,
        ended: oneshot::Receiver<()>,
    ) {
        tokio::select! {
            biased;
            _ = ended => {}
            () = self.keep_open() => {}
        }
    }

    async fn keep_open(&self) {
        let mut backoff = Backoff::default();
        let mut opened = self.open().await;
        loop {
            if let Some(stream) = opened {
                backoff.reset();
                self.deliver(stream).await;
            }
            backoff.wait().await;
            opened = self.open().await;
            self.tell(&reconnect_sentinel());
        }
    }

    async fn open(&self) -> Option<Box<dyn CoreStream>> {
        let opened = self.api.open_stream(&self.endpoint).await;
        let failed = |err: &ApiError| {
            let path = self.endpoint.split('?').next().unwrap_or_default();
            let reason = err.without_what_core_said();
            log::debug!("ws-manager: could not open {path}: {reason}");
        };
        opened.inspect_err(failed).ok()
    }

    async fn deliver(
        &self,
        mut stream: Box<dyn CoreStream>,
    ) {
        while let StreamEvent::Message(text) = stream.next().await {
            let frame = serde_json::from_str(&text).unwrap_or(Value::String(text));
            self.tell(&frame);
        }
    }

    fn tell(
        &self,
        data: &Value,
    ) {
        self.channels.tell(&self.endpoint, self.channel, data);
    }
}
