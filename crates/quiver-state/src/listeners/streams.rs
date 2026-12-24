use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tokio::task::JoinHandle;

use super::announce::{announce_if_local, SelfAnnounceHook};
use super::catalog_stream::open_catalog;
use super::download_stream::{open_downloads, DownloadStream};
use super::host_link::HostLink;
use super::last_returns::LastReturns;
use super::library_keeper::LibraryKeeper;
use super::runtime_stream::open_runtime;
use super::tree_follower::TreeFollower;
use crate::connection::{Backend, ConnectionsSnapshot};
use crate::core_api::CoreApi;
use crate::domain::ConnectionStatus;
use crate::downloads::DownloadStore;
use crate::library::LibraryStore;
use crate::persistence::entity_stream::ArrowStream;
use crate::persistence::version::maybe_wipe_on_version_change;
use crate::persistence::{EntityCache, KeyValueStore};
use crate::queries::keys::{
    arrow_detail_prefix, collection_prefix, followed_collections_key, home_key,
};
use crate::queries::{Host, QueryClient};
use crate::saved_settings::SavedSettings;
use crate::store::{ArrowStore, StatusStore};
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};

const REFRESHED_ENDPOINT: &str = "/v0/arrow?user_installed=false";

pub struct ListenerDeps {
    pub api: Arc<dyn CoreApi>,
    pub ws: WsManager,
    pub backend: Arc<dyn Backend>,
    pub cache: Arc<EntityCache>,
    pub key_value: Arc<dyn KeyValueStore>,
    pub arrows: ArrowStore,
    pub library: LibraryStore,
    pub status: StatusStore,
    pub host: Host,
    pub downloads: DownloadStore,
    pub saved: SavedSettings,
    pub queries: Option<QueryClient>,
    pub announce: Arc<dyn SelfAnnounceHook>,
}

struct Streams {
    _arrow: ArrowStream,
    _runtime: Subscription,
    _downloads: DownloadStream,
    _refresh: Option<Subscription>,
    last_returns: JoinHandle<()>,
}

impl Drop for Streams {
    fn drop(&mut self) {
        self.last_returns.abort();
    }
}

#[derive(Default)]
struct Lifecycle {
    start_pending: u32,
    streams: Option<Streams>,
}

struct Inner {
    deps: ListenerDeps,
    generation: Arc<AtomicU64>,
    turn: AtomicU64,
    lifecycle: Mutex<Lifecycle>,
}

pub struct Listeners {
    inner: Arc<Inner>,
    task: JoinHandle<()>,
}

impl Drop for Listeners {
    fn drop(&mut self) {
        self.task.abort();
        self.inner.stop_streams();
    }
}

struct PendingGuard<'a>(&'a Inner);

impl<'a> PendingGuard<'a> {
    fn new(inner: &'a Inner) -> Self {
        inner.lifecycle().start_pending += 1;
        Self(inner)
    }
}

impl Drop for PendingGuard<'_> {
    fn drop(&mut self) {
        self.0.lifecycle().start_pending -= 1;
    }
}

pub async fn setup_listeners(deps: ListenerDeps) -> Listeners {
    maybe_wipe_on_version_change(&deps.cache, deps.key_value.as_ref());
    let mut statuses = deps.backend.on_core_status();
    let mut connections = deps.backend.on_connections_changed();
    let inner = Arc::new(Inner {
        deps,
        generation: Arc::new(AtomicU64::new(0)),
        turn: AtomicU64::new(0),
        lifecycle: Mutex::default(),
    });
    let looping = inner.clone();
    let task = tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                Some(status) = statuses.recv() => looping.on_status(status),
                Some(changed) = connections.recv() => looping.enter_host(&changed.active_id),
                else => return,
            }
        }
    });
    inner.adopt_running_core().await;
    Listeners { inner, task }
}

impl Inner {
    fn lifecycle(&self) -> std::sync::MutexGuard<'_, Lifecycle> {
        self.lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    fn turn(&self) -> u64 {
        self.turn.load(Ordering::SeqCst)
    }

    fn stop_streams(&self) {
        let streams = self.lifecycle().streams.take();
        self.deps.arrows.set_catalog_refresh(|| {});
        drop(streams);
    }

    fn enter_host(
        &self,
        host: &str,
    ) {
        self.deps.host.enter(host);
        self.show_library_of(host);
    }

    fn show_library_of(
        &self,
        host: &str,
    ) {
        if self.deps.library.is_of(host) {
            return;
        }
        self.deps.arrows.reset();
        self.deps.library.enter(host);
    }

    fn spawn_announce(&self) {
        tokio::spawn(announce_if_local(
            self.deps.backend.clone(),
            self.deps.announce.clone(),
        ));
    }

    fn on_status(
        self: &Arc<Self>,
        status: ConnectionStatus,
    ) {
        if status == ConnectionStatus::Ready {
            let (generation, turn) = (self.generation(), self.turn());
            self.spawn_announce();
            let this = self.clone();
            tokio::spawn(async move {
                if let Err(err) = this.begin_streams(generation).await {
                    log::error!("core-store: could not start the streams: {err}");
                    return;
                }
                this.set_ready_if_current(turn);
            });
            return;
        }
        self.turn.fetch_add(1, Ordering::SeqCst);
        let problem = self.deps.backend.problem();
        self.deps.status.set_problem(problem);
        self.deps.status.set_status(status);
        if status == ConnectionStatus::Starting {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_streams();
            self.deps.arrows.reset();
        }
    }

    fn set_ready_if_current(
        &self,
        turn: u64,
    ) {
        if self.turn() == turn {
            self.deps.status.set_status(ConnectionStatus::Ready);
        }
    }

    async fn begin_streams(
        self: &Arc<Self>,
        generation: u64,
    ) -> crate::Result<()> {
        let _pending = PendingGuard::new(self);
        let snapshot = self.deps.backend.get_connections().await?;
        if self.generation() != generation {
            return Ok(());
        }
        self.start_streams(&snapshot);
        Ok(())
    }

    async fn adopt_running_core(self: &Arc<Self>) {
        let (generation, turn) = (self.generation(), self.turn());
        if !self.deps.api.is_reachable().await {
            return;
        }
        {
            let lifecycle = self.lifecycle();
            if self.generation() != generation
                || lifecycle.start_pending > 0
                || lifecycle.streams.is_some()
            {
                return;
            }
        }
        self.spawn_announce();
        if let Err(err) = self.begin_streams(generation).await {
            log::error!("core-store: failed to adopt an already-running core: {err}");
        }
        self.set_ready_if_current(turn);
    }

    fn start_streams(
        self: &Arc<Self>,
        snapshot: &ConnectionsSnapshot,
    ) {
        self.stop_streams();
        let deps = &self.deps;
        self.show_library_of(&snapshot.active_id);
        let link = HostLink::to_active(deps.backend.clone(), deps.host.clone(), snapshot);
        link.connect();
        let tree = TreeFollower::new(
            deps.arrows.clone(),
            deps.library.clone(),
            &snapshot.active_id,
        );
        let keeper = LibraryKeeper::new(deps.saved.clone(), deps.downloads.clone(), tree);
        let listed = snapshot.connections.iter().map(|host| host.id.clone());
        keeper.connected(&listed.collect());
        let streams = Streams {
            _arrow: open_catalog(deps, &self.generation, link, keeper.clone()),
            _refresh: deps
                .queries
                .as_ref()
                .map(|queries| open_refreshed(&deps.ws, queries)),
            _runtime: open_runtime(&deps.ws, &deps.arrows),
            _downloads: open_downloads(
                deps.api.clone(),
                deps.ws.clone(),
                deps.host.clone(),
                deps.downloads.clone(),
                keeper,
            ),
            last_returns: LastReturns {
                api: deps.api.clone(),
                host: deps.host.clone(),
                arrows: deps.arrows.clone(),
                downloads: deps.downloads.clone(),
                connection_id: snapshot.active_id.clone(),
            }
            .open(),
        };
        self.lifecycle().streams = Some(streams);
    }
}

fn open_refreshed(
    ws: &WsManager,
    queries: &QueryClient,
) -> Subscription {
    let queries = queries.clone();
    ws.subscribe(REFRESHED_ENDPOINT, move |data| {
        if is_reconnect_sentinel(data) {
            queries.invalidate(&home_key());
            queries.invalidate(&followed_collections_key());
        }
        queries.invalidate(&arrow_detail_prefix());
        queries.invalidate(&collection_prefix());
    })
}
