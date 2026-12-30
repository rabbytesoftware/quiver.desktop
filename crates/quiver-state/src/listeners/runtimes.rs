use std::sync::Arc;

use tokio::sync::Notify;
use tokio::task::JoinHandle;

use super::now::Now;
use crate::core_api::CoreApi;
use crate::downloads::DownloadStore;
use crate::queries::runtimes::fetch_runtimes;
use crate::transport::backoff::Backoff;
use crate::{Error, Result};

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
        let runtimes = fetch_runtimes(pinned.api.as_ref()).await?;
        self.downloads
            .read_ended(&self.host, &runtimes, (self.now)());
        Ok(())
    }

    fn failed(
        &self,
        err: &Error,
    ) {
        let reason = err.without_what_core_said();
        log::debug!("what is under way could not be read: {reason}");
        if !matches!(err, Error::HostChanged) {
            self.downloads.read_failed(&self.host);
        }
    }

    async fn read_until_answered(&self) {
        let mut backoff = Backoff::default();
        self.downloads.read_began(&self.host);
        loop {
            let asked_again = self.downloads.asked_again();
            self.downloads.begin_runtimes(&self.host);
            match self.read().await {
                Ok(()) => return,
                Err(err) => self.failed(&err),
            }
            tokio::select! {
                () = backoff.wait() => {}
                () = asked_again => backoff.reset(),
            }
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
