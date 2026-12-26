use std::sync::Arc;

use quiver_core_client::NewRoute;
use tokio::sync::futures::Notified;

use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::DownloadQueue;
use crate::downloads::DownloadStore;
use crate::dto::download::{to_download_queue, DownloadQueueDto};
use crate::queries::download_mutations::DOWNLOADS_PATH;
use crate::queries::Host;
use crate::transport::backoff::Backoff;
use crate::{Error, Result};

pub(super) struct QueueAsker {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) host: Host,
    pub(super) connection_id: String,
    pub(super) downloads: DownloadStore,
}

impl QueueAsker {
    async fn read(&self) -> Result<DownloadQueue> {
        let pinned = self.api.pin().await;
        if pinned.host != self.connection_id {
            return Err(Error::HostChanged);
        }
        let read = pinned.api.get::<DownloadQueueDto>(DOWNLOADS_PATH);
        let queue = self.host.ask(NewRoute::Downloads, read).await?;
        Ok(to_download_queue(queue))
    }

    fn failed(
        &self,
        err: &Error,
    ) {
        log::debug!(
            "downloads: the queue could not be read: {}",
            err.without_what_core_said()
        );
        if !matches!(err, Error::HostChanged) {
            self.downloads.read_failed(&self.connection_id);
        }
    }

    async fn wait(
        &self,
        backoff: &mut Backoff,
        asked_again: Notified<'_>,
    ) {
        tokio::select! {
            () = backoff.wait() => {}
            () = asked_again => {
                backoff.reset();
                self.downloads.read_began(&self.connection_id);
            }
        }
    }

    pub(super) async fn ask(&self) -> Option<DownloadQueue> {
        let mut backoff = Backoff::default();
        self.downloads.read_began(&self.connection_id);
        loop {
            let asked_again = self.downloads.asked_again();
            match self.read().await {
                Ok(queue) => return Some(queue),
                Err(_) if !self.host.supports(NewRoute::Downloads) => return None,
                Err(err) => self.failed(&err),
            }
            self.wait(&mut backoff, asked_again).await;
        }
    }
}
