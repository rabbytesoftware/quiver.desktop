mod lifecycle;
mod listener_deps;
mod listeners;
mod listening;
mod pending_guard;

use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use tokio::task::JoinHandle;

use super::download_stream::DownloadStream;
use crate::persistence::entity_stream::ArrowStream;
use crate::persistence::version::maybe_wipe_on_version_change;
use crate::queries::keys::{
    arrow_detail_prefix, collection_prefix, followed_collections_key, home_key,
};
use crate::queries::QueryClient;
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};
use lifecycle::Lifecycle;
use listening::Listening;
use pending_guard::PendingGuard;

pub use listener_deps::ListenerDeps;
pub use listeners::Listeners;

const REFRESHED_ENDPOINT: &str = "/v0/arrow?user_installed=false";

struct Streams {
    _arrow: ArrowStream,
    _runtime: Subscription,
    _downloads: DownloadStream,
    _refresh: Option<Subscription>,
    last_returns: JoinHandle<()>,
    known_starts: JoinHandle<()>,
    runtimes: JoinHandle<()>,
}

impl Drop for Streams {
    fn drop(&mut self) {
        self.last_returns.abort();
        self.known_starts.abort();
        self.runtimes.abort();
    }
}

pub async fn setup_listeners(deps: ListenerDeps) -> Listeners {
    maybe_wipe_on_version_change(&deps.cache, deps.key_value.as_ref());
    let mut statuses = deps.backend.on_core_status();
    let mut connections = deps.backend.on_connections_changed();
    let inner = Arc::new(Listening {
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
