use std::sync::Arc;

use tokio::sync::Notify;
use tokio::task::JoinHandle;

use super::now::Now;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::downloads::DownloadStore;
use crate::dto::runtime::{to_runtime_update, RuntimeUpdateDto};
use crate::transport::backoff::Backoff;
use crate::{Error, Result};

pub(super) const RUNTIME_ENDPOINT: &str = "/v0/runtime";

pub(super) struct Runtimes {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) downloads: DownloadStore,
    pub(super) host: String,
    pub(super) now: Now,
    pub(super) reconnected: Arc<Notify>,
}

impl Runtimes {
    async fn read(&self) -> Result<()> {
        let pinned = self.api.pin().await;
        if pinned.host != self.host {
            return Err(Error::HostChanged);
        }
        self.downloads.begin_runtimes(&self.host);
        let runtimes: Vec<RuntimeUpdateDto> = pinned.api.get(RUNTIME_ENDPOINT).await?;
        let runtimes: Vec<_> = runtimes.into_iter().map(to_runtime_update).collect();
        self.downloads
            .read_runtimes(&self.host, &runtimes, (self.now)());
        Ok(())
    }

    async fn read_until_answered(&self) {
        let mut backoff = Backoff::default();
        while let Err(err) = self.read().await {
            let reason = err.without_what_core_said();
            log::debug!("what is under way could not be read: {reason}");
            backoff.wait().await;
        }
    }

    async fn follow(self) {
        loop {
            self.read_until_answered().await;
            self.reconnected.notified().await;
        }
    }

    pub(super) fn open(self) -> JoinHandle<()> {
        tokio::spawn(self.follow())
    }
}
