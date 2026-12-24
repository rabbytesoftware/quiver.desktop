use std::sync::Arc;

use quiver_core_client::NewRoute;

use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::DownloadQueue;
use crate::dto::download::{to_download_queue, DownloadQueueDto};
use crate::queries::download_mutations::DOWNLOADS_PATH;
use crate::queries::Host;
use crate::transport::backoff::Backoff;
use crate::{Error, Result};

pub(super) struct QueueAsker {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) host: Host,
    pub(super) connection_id: String,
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

    pub(super) async fn ask(&self) -> Option<DownloadQueue> {
        let mut backoff = Backoff::default();
        loop {
            match self.read().await {
                Ok(queue) => return Some(queue),
                Err(_) if !self.host.supports(NewRoute::Downloads) => return None,
                Err(err) => log::debug!(
                    "downloads: the queue could not be read: {}",
                    err.without_what_core_said()
                ),
            }
            backoff.wait().await;
        }
    }
}
