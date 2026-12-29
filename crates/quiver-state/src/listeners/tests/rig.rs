use std::sync::Arc;

use tokio::sync::{mpsc, Notify};

use super::Hook;
use crate::connection::FakeBackend;
use crate::core_api::FakeCoreApi;
use crate::domain::ConnectionStatus;
use crate::downloads::DownloadStore;
use crate::library::LibraryStore;
use crate::listeners::streams::{setup_listeners, ListenerDeps, Listeners};
use crate::listeners::AnnouncedRows;
use crate::persistence::{EntityCache, InMemoryKeyValueStore};
use crate::queries::{Host, QueryClient};
use crate::saved_settings::SavedSettings;
use crate::store::{ArrowStore, StatusStore};
use crate::transport::ws_manager::WsManager;

pub(super) const NOW: i64 = 1_772_721_300_000;

pub(super) struct Rig {
    pub(super) api: FakeCoreApi,
    pub(super) backend: Arc<FakeBackend>,
    pub(super) cache: Arc<EntityCache>,
    pub(super) kv: Arc<InMemoryKeyValueStore>,
    pub(super) arrows: ArrowStore,
    pub(super) library: LibraryStore,
    pub(super) status: StatusStore,
    pub(super) host: Host,
    pub(super) downloads: DownloadStore,
    pub(super) saved: SavedSettings,
    pub(super) queries: QueryClient,
    pub(super) announced: mpsc::UnboundedReceiver<()>,
    pub(super) announced_tx: mpsc::UnboundedSender<()>,
    pub(super) announced_rows: Arc<AnnouncedRows>,
}

impl Rig {
    pub(super) async fn setup(
        &self,
        park: Option<Arc<Notify>>,
        with_queries: bool,
    ) -> Listeners {
        setup_listeners(ListenerDeps {
            api: Arc::new(self.api.clone()),
            ws: WsManager::new(Arc::new(self.api.clone())),
            backend: self.backend.clone(),
            cache: self.cache.clone(),
            key_value: self.kv.clone(),
            arrows: self.arrows.clone(),
            library: self.library.clone(),
            status: self.status.clone(),
            host: self.host.clone(),
            downloads: self.downloads.clone(),
            saved: self.saved.clone(),
            queries: with_queries.then(|| self.queries.clone()),
            announce: Arc::new(Hook {
                announced: self.announced_tx.clone(),
                park,
            }),
            announced_rows: self.announced_rows.clone(),
            now: Arc::new(|| NOW),
        })
        .await
    }

    pub(super) async fn wait_status(
        &self,
        wanted: ConnectionStatus,
    ) {
        let mut rx = self.status.store().subscribe();
        while self.status.status() != wanted {
            rx.changed().await.unwrap();
        }
    }

    pub(super) async fn wait_arrows(
        &self,
        what: impl Fn(&ArrowStore) -> bool,
    ) {
        let mut rx = self.arrows.store().subscribe();
        while !what(&self.arrows) {
            rx.changed().await.unwrap();
        }
    }

    pub(super) async fn ready(&self) -> Listeners {
        self.ready_with("a@v1").await
    }

    pub(super) async fn ready_with(
        &self,
        arrow: &str,
    ) -> Listeners {
        self.api.set_reachable(false);
        let listeners = self.setup(None, true).await;
        self.backend.emit_status(ConnectionStatus::Ready);
        self.wait_status(ConnectionStatus::Ready).await;
        self.wait_arrows(|arrows| arrows.entry(arrow).is_some())
            .await;
        listeners
    }
}
