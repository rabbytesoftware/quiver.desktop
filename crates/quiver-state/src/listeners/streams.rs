use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tokio::task::JoinHandle;

use super::announce::{announce_if_local, SelfAnnounceHook};
use super::catalog_stream::open_catalog;
use super::download_stream::{open_downloads, DownloadStream};
use super::host_link::HostLink;
use super::runtime_stream::open_runtime;
use super::settings_keeper::SettingsKeeper;
use crate::connection::{Backend, ConnectionsSnapshot};
use crate::core_api::CoreApi;
use crate::domain::ConnectionStatus;
use crate::downloads::DownloadStore;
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

/// Arrows that are not in the library: core pushes one here when it refreshes a manifest it had
/// served from an expired cache, so a screen that showed the old one re-reads. The library stream
/// (`user_installed` defaulting to true) never carries these.
const REFRESHED_ENDPOINT: &str = "/v0/arrow?user_installed=false";

pub struct ListenerDeps {
    pub api: Arc<dyn CoreApi>,
    pub ws: WsManager,
    pub backend: Arc<dyn Backend>,
    pub cache: Arc<EntityCache>,
    /// Where the cache-version marker lives (`maybe_wipe_on_version_change`).
    pub key_value: Arc<dyn KeyValueStore>,
    pub arrows: ArrowStore,
    pub status: StatusStore,
    pub host: Host,
    pub downloads: DownloadStore,
    pub saved: SavedSettings,
    /// Absent when nothing renders arrow details or collections, so there is nothing to refresh.
    pub queries: Option<QueryClient>,
    pub announce: Arc<dyn SelfAnnounceHook>,
}

/// Everything one connection's streams hold open. Dropping it closes them.
struct Streams {
    _arrow: ArrowStream,
    _runtime: Subscription,
    _downloads: DownloadStream,
    _refresh: Option<Subscription>,
}

#[derive(Default)]
struct Lifecycle {
    start_pending: u32,
    streams: Option<Streams>,
}

struct Inner {
    deps: ListenerDeps,
    /// Bumped on every `starting`: any start that began under an older generation must not land.
    generation: Arc<AtomicU64>,
    lifecycle: Mutex<Lifecycle>,
}

/// Dropping it stops the status loop and closes the streams.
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

/// Starts listening to core status and adopts an already-running core. Returns once that adoption
/// has settled (like the TS `await setupListeners()`).
pub async fn setup_listeners(deps: ListenerDeps) -> Listeners {
    maybe_wipe_on_version_change(&deps.cache, deps.key_value.as_ref());
    let mut statuses = deps.backend.on_core_status();
    let inner = Arc::new(Inner {
        deps,
        generation: Arc::new(AtomicU64::new(0)),
        lifecycle: Mutex::default(),
    });
    let looping = inner.clone();
    let task = tokio::spawn(async move {
        while let Some(status) = statuses.recv().await {
            looping.on_status(status);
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

    fn stop_streams(&self) {
        let streams = self.lifecycle().streams.take();
        self.deps.arrows.set_catalog_refresh(|| {});
        drop(streams);
    }

    fn spawn_announce(&self) {
        tokio::spawn(announce_if_local(
            self.deps.backend.clone(),
            self.deps.announce.clone(),
        ));
    }

    /// The synchronous half of a status event, so events are handled in the order they arrive;
    /// whatever has to wait is spawned.
    fn on_status(
        self: &Arc<Self>,
        status: ConnectionStatus,
    ) {
        if status == ConnectionStatus::Ready {
            // Captured before begin_streams's own awaits, not read afterwards: it must see the
            // generation this ready belongs to, even if a later `starting` (which bumps it) lands
            // before it finishes. The announce is fire-and-forget on purpose -- it never blocks
            // (or is blocked by) the primary catalog load begin_streams performs.
            let generation = self.generation();
            self.spawn_announce();
            let this = self.clone();
            tokio::spawn(async move {
                if let Err(err) = this.begin_streams(generation).await {
                    log::error!("core-store: could not start the streams: {err}");
                    return;
                }
                this.set_ready_if_current(generation);
            });
            return;
        }
        self.deps.status.set_status(status);
        if status == ConnectionStatus::Starting {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_streams();
            self.deps.arrows.reset();
        }
    }

    /// The store must not claim ready before the streams exist: the runtime subscription
    /// begin_streams just opened is the ONLY channel that confirms an action's progress, and the
    /// daemon does not replay a broadcast fired before a subscriber existed. Reporting ready any
    /// earlier lets a UI gated on this status act before anything is listening for the result, and
    /// that action's outcome is then lost until a full reload re-seeds from a REST GET. Guarded on
    /// generation for the same reason begin_streams itself is: a `starting` that superseded this
    /// ready while it awaited must not resurrect it as ready afterwards.
    fn set_ready_if_current(
        &self,
        generation: u64,
    ) {
        if self.generation() == generation {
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
        let generation = self.generation();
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
        // Only once the runtime stream this generation wanted is actually subscribed.
        self.set_ready_if_current(generation);
    }

    fn start_streams(
        self: &Arc<Self>,
        snapshot: &ConnectionsSnapshot,
    ) {
        self.stop_streams();
        let deps = &self.deps;
        let link = HostLink::to_active(deps.backend.clone(), deps.host.clone(), snapshot);
        match &link {
            Some(link) => link.connect(),
            None => deps.host.connect(&snapshot.active_id),
        }
        let keeper = SettingsKeeper::new(
            deps.saved.clone(),
            deps.arrows.clone(),
            deps.downloads.clone(),
            &snapshot.active_id,
        );
        keeper.settle();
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
