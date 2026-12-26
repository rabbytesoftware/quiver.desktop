use std::sync::Arc;

use tokio::task::JoinHandle;

use super::followed_downloads::FollowedDownloads;
use super::library_keeper::LibraryKeeper;
use super::queue_asker::QueueAsker;
use crate::core_api::CoreApi;
use crate::downloads::DownloadStore;
use crate::queries::Host;
use crate::transport::ws_manager::WsManager;

pub(super) struct DownloadStream {
    task: JoinHandle<()>,
}

impl Drop for DownloadStream {
    fn drop(&mut self) {
        self.task.abort();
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
        downloads: downloads.clone(),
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
    use crate::dto::download::{to_download_progress, to_download_queue};
    use crate::library::LibraryStore;
    use crate::listeners::tree_follower::TreeFollower;
    use crate::persistence::InMemoryKeyValueStore;
    use crate::queries::download_mutations::DOWNLOADS_PATH;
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
        let empty = HostDownloads {
            is_known: true,
            heard: shown.heard.clone(),
            ..HostDownloads::default()
        };
        assert_eq!(shown, empty);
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

    #[tokio::test(start_paused = true)]
    async fn a_queue_that_could_not_be_read_is_asked_for_at_once_when_the_person_asks() {
        let api = FakeCoreApi::new();
        api.route_error(Method::Get, DOWNLOADS_PATH, SERVER_ERROR, "not yet");
        let rig = open(api);
        wait(&rig.downloads, |d| d.has_failed).await;
        let example = serde_json::from_str(DOWNLOAD_QUEUE).unwrap();
        rig.api.answer_downloads(&example);
        let asked = tokio::time::Instant::now();
        rig.downloads.try_again(LOCAL_CONNECTION_ID);
        let shown = wait(&rig.downloads, |d| d.is_known).await;
        assert_eq!((shown.has_failed, asked.elapsed().as_secs()), (false, 0));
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
