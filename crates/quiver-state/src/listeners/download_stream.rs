use std::sync::Arc;

use quiver_core_client::NewRoute;
use serde_json::Value;
use tokio::task::JoinHandle;

use super::library_keeper::LibraryKeeper;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::downloads::DownloadStore;
use crate::dto::download::{
    to_download_progress, to_download_queue, DownloadMessageDto, DownloadQueueDto,
};
use crate::queries::download_mutations::DOWNLOADS_PATH;
use crate::queries::Host;
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};

pub(super) struct DownloadStream {
    task: JoinHandle<()>,
}

impl Drop for DownloadStream {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn on_message(
    downloads: &DownloadStore,
    keeper: &LibraryKeeper,
    data: &Value,
) {
    if is_reconnect_sentinel(data) {
        keeper.queue_is_unknown();
        return;
    }
    match serde_json::from_value(data.clone()) {
        Ok(DownloadMessageDto::Queue(queue)) => {
            downloads.set_queue(keeper.host(), to_download_queue(queue));
            keeper.queue_was_read();
        }
        Ok(DownloadMessageDto::Progress(progress)) => {
            downloads.set_progress(keeper.host(), to_download_progress(progress));
        }
        Err(err) => log::warn!("downloads: ignoring a malformed message: {err}"),
    }
}

fn subscribe(
    ws: &WsManager,
    downloads: &DownloadStore,
    keeper: LibraryKeeper,
) -> Subscription {
    let downloads = downloads.clone();
    ws.subscribe(DOWNLOADS_PATH, move |data| {
        on_message(&downloads, &keeper, data)
    })
}

async fn wait_for_downloads(
    api: &dyn CoreApi,
    host: &Host,
    keeper: &LibraryKeeper,
) {
    loop {
        let seen = host.connected();
        let read = api.get::<DownloadQueueDto>(DOWNLOADS_PATH);
        if let Err(err) = host.ask(NewRoute::Downloads, read).await {
            log::debug!("downloads: the queue could not be read: {err}");
        }
        if host.supports(NewRoute::Downloads) {
            return;
        }
        keeper.queue_was_read();
        host.wait_connected_after(seen).await;
    }
}

pub(super) fn open_downloads(
    api: Arc<dyn CoreApi>,
    ws: WsManager,
    host: Host,
    downloads: DownloadStore,
    keeper: LibraryKeeper,
) -> DownloadStream {
    let task = tokio::spawn(async move {
        wait_for_downloads(api.as_ref(), &host, &keeper).await;
        let _open = subscribe(&ws, &downloads, keeper);
        std::future::pending::<()>().await;
    });
    DownloadStream { task }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::fake_examples::{DOWNLOAD_PROGRESS, DOWNLOAD_QUEUE, DOWNLOAD_QUEUE_EMPTY};
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::LOCAL_CONNECTION_ID;
    use crate::downloads::HostDownloads;
    use crate::library::LibraryStore;
    use crate::listeners::tree_follower::TreeFollower;
    use crate::persistence::InMemoryKeyValueStore;
    use crate::saved_settings::in_memory_settings;
    use crate::store::ArrowStore;

    struct Rig {
        api: FakeCoreApi,
        host: Host,
        downloads: DownloadStore,
        _stream: DownloadStream,
    }

    fn tree() -> TreeFollower {
        let library = LibraryStore::new(Arc::new(InMemoryKeyValueStore::new()));
        TreeFollower::new(ArrowStore::default(), library, LOCAL_CONNECTION_ID)
    }

    fn open(api: FakeCoreApi) -> Rig {
        let core: Arc<dyn CoreApi> = Arc::new(api.clone());
        let host = Host::new(core.clone(), Arc::default());
        let downloads = DownloadStore::default();
        let ws = WsManager::new(core.clone());
        let keeper = LibraryKeeper::new(in_memory_settings(), downloads.clone(), tree());
        let stream = open_downloads(core, ws, host.clone(), downloads.clone(), keeper);
        Rig {
            api,
            host,
            downloads,
            _stream: stream,
        }
    }

    async fn wait(
        downloads: &DownloadStore,
        until: impl Fn(&HostDownloads) -> bool,
    ) -> HostDownloads {
        let mut changes = downloads.store().subscribe();
        while !until(&downloads.of(LOCAL_CONNECTION_ID)) {
            changes.changed().await.unwrap();
        }
        downloads.of(LOCAL_CONNECTION_ID)
    }

    #[tokio::test]
    async fn the_queue_and_its_progress_come_from_the_stream() {
        let rig = open(FakeCoreApi::with_examples().unwrap());
        let shown = wait(&rig.downloads, |d| !d.queue.jobs.is_empty()).await;
        let example = serde_json::from_str(DOWNLOAD_QUEUE).unwrap();
        assert_eq!(shown.queue, to_download_queue(example));

        let stream = rig.api.wait_stream(DOWNLOADS_PATH, 0).await;
        stream.send_text(DOWNLOAD_PROGRESS);
        let shown = wait(&rig.downloads, |d| d.progress.is_some()).await;
        let example = serde_json::from_str(DOWNLOAD_PROGRESS).unwrap();
        assert_eq!(shown.progress, Some(to_download_progress(example)));

        stream.send_text("not a message");
        stream.send_text(DOWNLOAD_QUEUE_EMPTY);
        let shown = wait(&rig.downloads, |d| d.queue.jobs.is_empty()).await;
        assert_eq!(shown, HostDownloads::default());
    }

    #[tokio::test]
    async fn an_older_host_is_asked_again_only_on_a_new_connection() {
        let rig = open(FakeCoreApi::new());
        let mut changes = rig.host.store().subscribe();
        while rig.host.supports(NewRoute::Downloads) {
            changes.changed().await.unwrap();
        }
        assert_eq!(rig.api.open_count(DOWNLOADS_PATH), 0);

        let example = serde_json::from_str(DOWNLOAD_QUEUE).unwrap();
        rig.api.answer_downloads(&example);
        rig.host.connect(LOCAL_CONNECTION_ID);
        wait(&rig.downloads, |d| !d.queue.jobs.is_empty()).await;
        assert_eq!(rig.api.calls_to(Method::Get, DOWNLOADS_PATH), 2);
    }
}
