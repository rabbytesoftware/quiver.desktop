mod active_connection;
mod deps;
mod device_id;
mod listing;
mod merge;
mod moved_address;
mod remote_changes;
mod saved_remotes;
mod sight;
mod status;
mod switch;
#[cfg(test)]
mod testing;
mod wishes;

use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};
use tokio::task::JoinHandle;

use crate::bridge::WsBridgeManager;
use crate::local::LocalConnection;
use crate::remote::{check_remote_health, HttpsOnly};
use crate::self_announce::SelfAnnounce;
use crate::transport::Transport;
use crate::types::{
    should_announce_self, ConnectionKind, ConnectionsState, CoreStatus, QuiverConnection,
};
use crate::{Error, Result};

pub use active_connection::ActiveConnection;
pub use deps::ManagerDeps;
use listing::Listing;
use saved_remotes::SavedRemotes;
pub use sight::Sight;
use status::{of_the_clock, Status, TickSource};
pub use switch::Announcing;
use wishes::Wishes;

const LOCAL: &str = "local";

pub struct ConnectionManager {
    active: Arc<RwLock<Arc<dyn QuiverConnection>>>,
    switching: Arc<Mutex<()>>,
    wishes: Wishes,
    remotes: Arc<SavedRemotes>,
    listing: Arc<Listing>,
    local: LocalConnection,
    https_only: Arc<HttpsOnly>,
    status: Status,
    deps: ManagerDeps,
}

impl ConnectionManager {
    pub fn new(deps: ManagerDeps) -> Self {
        let local = LocalConnection::new(deps.local.clone());
        Self::with_connection(Box::new(local.clone()), local, deps, of_the_clock())
    }

    fn with_connection(
        active: Box<dyn QuiverConnection>,
        local: LocalConnection,
        deps: ManagerDeps,
        ticks: TickSource,
    ) -> Self {
        let active = Arc::new(RwLock::new(Arc::from(active)));
        let remotes = Arc::new(SavedRemotes::new(Arc::clone(&deps.settings)));
        let listing = Listing {
            active: Arc::clone(&active),
            remotes: Arc::clone(&remotes),
            events: Arc::clone(&deps.events),
            telling: Mutex::default(),
        };
        Self {
            active,
            switching: Arc::default(),
            wishes: Wishes::default(),
            remotes,
            listing: Arc::new(listing),
            local,
            https_only: Arc::default(),
            status: Status::new(Arc::clone(&deps.events), ticks, Arc::clone(&deps.is_seen)),
            deps,
        }
    }

    pub fn bridge(&self) -> &Arc<WsBridgeManager> {
        &self.deps.bridge
    }

    pub async fn start(&self) {
        self.start_active().await;
    }

    async fn start_active(&self) -> Option<JoinHandle<()>> {
        let active = self.in_place().await;
        let wish = self.wishes.first(&active.config().id)?;
        let started = self.start_first(&wish, &*active).await;
        self.wishes.answered(&wish);
        started.ok().flatten()
    }

    async fn in_place(&self) -> Arc<dyn QuiverConnection> {
        Arc::clone(&*self.active.read().await)
    }

    fn follow(
        &self,
        connection: &dyn QuiverConnection,
        turn: u64,
        status: CoreStatus,
    ) {
        let announce = self.announcer_of(connection);
        self.status
            .follow(turn, status, connection.transport(), announce);
    }

    fn announcer_of(
        &self,
        connection: &dyn QuiverConnection,
    ) -> Option<Arc<dyn SelfAnnounce>> {
        if !should_announce_self(connection.config().kind) {
            return None;
        }
        self.deps.self_announce.clone()
    }

    fn announce_on_ready(
        &self,
        connection: &dyn QuiverConnection,
        status: CoreStatus,
    ) -> Option<JoinHandle<()>> {
        if status != CoreStatus::Ready {
            return None;
        }
        let hook = self.announcer_of(connection)?;
        let transport = connection.transport();
        Some(tokio::spawn(async move { hook.announce(transport).await }))
    }

    pub fn window_shown(&self) {
        self.status.window_shown();
    }

    pub fn window_focused(&self) {
        self.status.window_focused();
    }

    pub fn computer_woke(&self) {
        self.status.computer_woke();
    }

    pub async fn check_remote_health(
        &self,
        url: &str,
    ) -> Result<String> {
        check_remote_health(url, &self.https_only).await
    }

    pub fn reason_it_is_lost(&self) -> Option<Error> {
        self.status.reason()
    }

    pub async fn get_connections(&self) -> ConnectionsState {
        self.listing.state().await
    }

    pub async fn transport(&self) -> Arc<dyn Transport> {
        self.status.watched(self.in_place().await.transport())
    }

    pub async fn active_connection(&self) -> ActiveConnection {
        let active = self.in_place().await;
        ActiveConnection {
            id: active.config().id.clone(),
            transport: self.status.watched(active.transport()),
        }
    }

    pub async fn shutdown(&self) {
        self.wishes.close();
        let _switching = self.switching.lock().await;
        self.status.end();
        let active = self.in_place().await;
        active.quit().await;
        if active.config().kind != ConnectionKind::Local {
            self.local.quit().await;
        }
    }
}

#[cfg(test)]
mod tests;
