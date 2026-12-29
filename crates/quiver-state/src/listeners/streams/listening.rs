use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::Notify;

use super::{open_refreshed, Lifecycle, ListenerDeps, PendingGuard, Streams};
use crate::connection::ConnectionsSnapshot;
use crate::domain::ConnectionStatus;
use crate::listeners::announce::announce_if_local;
use crate::listeners::catalog_stream::open_catalog;
use crate::listeners::download_stream::open_downloads;
use crate::listeners::host_link::HostLink;
use crate::listeners::known_starts::KnownStarts;
use crate::listeners::last_returns::LastReturns;
use crate::listeners::library_keeper::LibraryKeeper;
use crate::listeners::runtime_stream::RuntimeStream;
use crate::listeners::runtimes::Runtimes;
use crate::listeners::tree_follower::TreeFollower;

pub(super) struct Listening {
    pub(super) deps: ListenerDeps,
    pub(super) generation: Arc<AtomicU64>,
    pub(super) turn: AtomicU64,
    pub(super) lifecycle: Mutex<Lifecycle>,
}

impl Listening {
    pub(super) fn lifecycle(&self) -> std::sync::MutexGuard<'_, Lifecycle> {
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

    pub(super) fn stop_streams(&self) {
        let streams = self.lifecycle().streams.take();
        self.deps.arrows.set_catalog_refresh(|| {});
        drop(streams);
    }

    pub(super) fn enter_host(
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

    pub(super) fn on_status(
        self: &Arc<Self>,
        status: ConnectionStatus,
    ) {
        if status == ConnectionStatus::Ready {
            let (generation, turn) = (self.generation(), self.turn());
            self.spawn_announce();
            tokio::spawn(self.clone().get_ready(generation, turn));
            return;
        }
        self.turn.fetch_add(1, Ordering::SeqCst);
        let problem = self.deps.backend.problem();
        self.deps.arrows.forget_removals();
        self.deps.status.set_problem(problem);
        self.deps.status.set_status(status);
        if status == ConnectionStatus::Starting {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_streams();
            self.deps.arrows.reset();
        }
    }

    async fn get_ready(
        self: Arc<Self>,
        generation: u64,
        turn: u64,
    ) {
        if let Err(err) = self.begin_streams(generation).await {
            log::error!("core-store: could not start the streams: {err}");
            return;
        }
        self.set_ready_if_current(turn);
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

    pub(super) async fn adopt_running_core(self: &Arc<Self>) {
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
        let reconnected = Arc::new(Notify::new());
        let streams = Streams {
            _arrow: open_catalog(deps, &self.generation, link, keeper.clone()),
            _refresh: deps
                .queries
                .as_ref()
                .map(|queries| open_refreshed(&deps.ws, queries)),
            _runtime: RuntimeStream {
                arrows: deps.arrows.clone(),
                downloads: deps.downloads.clone(),
                host: snapshot.active_id.clone(),
                now: deps.now.clone(),
                reconnected: reconnected.clone(),
            }
            .open(&deps.ws),
            runtimes: Runtimes {
                api: deps.api.clone(),
                downloads: deps.downloads.clone(),
                host: snapshot.active_id.clone(),
                now: deps.now.clone(),
                reconnected,
            }
            .open(),
            _downloads: open_downloads(
                deps.api.clone(),
                deps.ws.clone(),
                deps.host.clone(),
                deps.downloads.clone(),
                keeper.clone(),
            ),
            last_returns: LastReturns {
                api: deps.api.clone(),
                arrows: deps.arrows.clone(),
                downloads: deps.downloads.clone(),
                keeper: keeper.clone(),
            }
            .open(),
            known_starts: KnownStarts {
                api: deps.api.clone(),
                arrows: deps.arrows.clone(),
                cache: deps.cache.clone(),
                host: deps.host.clone(),
                keeper,
            }
            .open(),
        };
        self.lifecycle().streams = Some(streams);
    }
}
