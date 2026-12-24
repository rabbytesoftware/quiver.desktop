use std::sync::Arc;

use serde_json::Value;
use tokio::task::JoinHandle;

use super::library_keeper::LibraryKeeper;
use super::queue_asker::QueueAsker;
use crate::core_api::CoreApi;
use crate::domain::DownloadQueue;
use crate::downloads::DownloadStore;
use crate::dto::download::{to_download_progress, to_download_queue, DownloadMessageDto};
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
        Ok(DownloadMessageDto::Queue(queue)) => keeper.queue_was_read(to_download_queue(queue)),
        Ok(DownloadMessageDto::Progress(progress)) => {
            downloads.set_progress(keeper.host(), to_download_progress(progress));
        }
        Err(err) => log::warn!("downloads: ignoring a malformed message: {err}"),
    }
}

struct FollowedDownloads {
    ws: WsManager,
    downloads: DownloadStore,
    keeper: LibraryKeeper,
    open: Option<Subscription>,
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
        self.keeper.queue_was_answered(connection, queue);
    }

    async fn follow(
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

pub(super) fn open_downloads(
    api: Arc<dyn CoreApi>,
    ws: WsManager,
    host: Host,
    downloads: DownloadStore,
    keeper: LibraryKeeper,
) -> DownloadStream {
    let asker = QueueAsker {
        api,
        host,
        connection_id: keeper.host().into(),
    };
    let followed = FollowedDownloads {
        ws,
        downloads,
        keeper,
        open: None,
    };
    DownloadStream {
        task: tokio::spawn(followed.follow(asker)),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use quiver_core_client::NewRoute;

    use super::*;
    use crate::core_api::fake_examples::{DOWNLOAD_PROGRESS, DOWNLOAD_QUEUE, DOWNLOAD_QUEUE_EMPTY};
    use crate::core_api::{ApiError, ApiResult, FakeCoreApi, Method};
    use crate::domain::LOCAL_CONNECTION_ID;
    use crate::downloads::HostDownloads;
    use crate::library::LibraryStore;
    use crate::listeners::tree_follower::TreeFollower;
    use crate::persistence::InMemoryKeyValueStore;
    use crate::saved_settings::in_memory_settings;
    use crate::store::ArrowStore;

    const OK: u16 = 200;
    const NOT_FOUND: u16 = 404;
    const SERVER_ERROR: u16 = 500;

    struct Rig {
        api: FakeCoreApi,
        host: Host,
        downloads: DownloadStore,
        keeper: LibraryKeeper,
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
        let stream = open_downloads(core, ws, host.clone(), downloads.clone(), keeper.clone());
        Rig {
            api,
            host,
            downloads,
            keeper,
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
        rig.keeper.library_is_unknown();
        wait(&rig.downloads, |d| !d.queue.jobs.is_empty()).await;
        assert_eq!(rig.api.calls_to(Method::Get, DOWNLOADS_PATH), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn a_queue_that_could_not_be_read_is_asked_for_until_there_is_an_answer() {
        let api = FakeCoreApi::new();
        let refusals = Mutex::new(vec![SERVER_ERROR; 2]);
        api.route_fn(Method::Get, DOWNLOADS_PATH, move |_| {
            let refusal = refusals.lock().unwrap().pop();
            let queue = ApiResult {
                status: OK,
                data: serde_json::from_str(DOWNLOAD_QUEUE).unwrap(),
            };
            let refused = refusal.map(|status| ApiError::new("not yet", status));
            std::future::ready(refused.map_or(Ok(queue), Err))
        });
        let rig = open(api);
        wait(&rig.downloads, |d| !d.queue.jobs.is_empty()).await;
        assert_eq!(rig.api.calls_to(Method::Get, DOWNLOADS_PATH), 3);
    }

    #[tokio::test]
    async fn a_host_that_became_older_has_no_downloads_and_no_stream() {
        let rig = open(FakeCoreApi::with_examples().unwrap());
        wait(&rig.downloads, |d| !d.queue.jobs.is_empty()).await;
        let stream = rig.api.wait_stream(DOWNLOADS_PATH, 0).await;
        rig.api
            .route_error(Method::Get, DOWNLOADS_PATH, NOT_FOUND, "no such route");
        rig.keeper.library_is_unknown();
        wait(&rig.downloads, |d| d.queue.jobs.is_empty()).await;
        while !stream.is_dropped() {
            tokio::task::yield_now().await;
        }
    }
}
