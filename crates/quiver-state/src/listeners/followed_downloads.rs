use quiver_core_client::malformed;
use serde_json::Value;

use super::library_keeper::LibraryKeeper;
use super::queue_asker::QueueAsker;
use crate::domain::DownloadQueue;
use crate::downloads::DownloadStore;
use crate::dto::download::{to_download_progress, to_download_queue, DownloadMessageDto};
use crate::queries::download_mutations::DOWNLOADS_PATH;
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};

fn on_message(
    downloads: &DownloadStore,
    keeper: &LibraryKeeper,
    data: &Value,
) {
    if is_reconnect_sentinel(data) {
        return;
    }
    match serde_json::from_value(data.clone()) {
        Ok(DownloadMessageDto::Queue(queue)) => {
            downloads.set_queue(keeper.host(), to_download_queue(queue));
        }
        Ok(DownloadMessageDto::Progress(progress)) => {
            downloads.set_progress(keeper.host(), to_download_progress(progress));
        }
        Err(err) => log::warn!(
            "downloads: ignoring a malformed message: {}",
            malformed(&err)
        ),
    }
}

pub(super) struct FollowedDownloads {
    pub(super) ws: WsManager,
    pub(super) downloads: DownloadStore,
    pub(super) keeper: LibraryKeeper,
    pub(super) open: Option<Subscription>,
}

impl FollowedDownloads {
    fn subscribe(&self) -> Subscription {
        let (downloads, keeper) = (self.downloads.clone(), self.keeper.clone());
        self.ws.subscribe(DOWNLOADS_PATH, move |data| {
            on_message(&downloads, &keeper, data)
        })
    }

    fn answered(
        &mut self,
        connection: u64,
        queue: Option<DownloadQueue>,
    ) {
        match (&queue, &self.open) {
            (None, _) => self.open = None,
            (Some(_), None) => self.open = Some(self.subscribe()),
            (Some(_), Some(_)) => {}
        }
        let queue = queue.unwrap_or_default();
        if connection == self.keeper.connection() {
            self.downloads.set_queue(self.keeper.host(), queue);
        }
    }

    pub(super) async fn follow(
        mut self,
        asker: QueueAsker,
    ) {
        loop {
            let connection = self.keeper.connection();
            tokio::select! {
                queue = asker.ask() => self.answered(connection, queue),
                () = self.keeper.wait_for_a_connection_after(connection) => {}
            }
            self.keeper.wait_for_a_connection_after(connection).await;
        }
    }
}
