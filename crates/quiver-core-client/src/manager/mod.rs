//! The set of connections: local plus saved remotes, which one is active, and
//! how to switch between them without wedging the app.

mod active_connection;
mod deps;
mod device_id;
mod merge;
mod moved_address;
mod remote_changes;
mod saved_remotes;
mod sight;
mod status;
mod switch;
#[cfg(test)]
mod testing;

use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};
use tokio::task::JoinHandle;

use crate::bridge::WsBridgeManager;
use crate::local::LocalConnection;
use crate::remote::{check_remote_health, HttpsOnly};
use crate::self_announce::SelfAnnounce;
use crate::transport::Transport;
use crate::types::{should_announce_self, ConnectionsState, CoreStatus, QuiverConnection};
use crate::{Error, Result};

pub use active_connection::ActiveConnection;
pub use deps::ManagerDeps;
use merge::connections_of;
use saved_remotes::SavedRemotes;
pub use sight::Sight;
use status::{of_the_clock, Status, TickSource};

const LOCAL: &str = "local";

pub struct ConnectionManager {
    active: Arc<RwLock<Box<dyn QuiverConnection>>>,
    switching: Arc<Mutex<()>>,
    remotes: Arc<SavedRemotes>,
    https_only: Arc<HttpsOnly>,
    status: Status,
    deps: ManagerDeps,
}

impl ConnectionManager {
    pub fn new(deps: ManagerDeps) -> Self {
        let local = LocalConnection::new(deps.local.clone());
        Self::with_connection(Box::new(local), deps, of_the_clock())
    }

    fn with_connection(
        active: Box<dyn QuiverConnection>,
        deps: ManagerDeps,
        ticks: TickSource,
    ) -> Self {
        Self {
            active: Arc::new(RwLock::new(active)),
            switching: Arc::default(),
            remotes: Arc::new(SavedRemotes::new(Arc::clone(&deps.settings))),
            https_only: Arc::default(),
            status: Status::new(Arc::clone(&deps.events), ticks, Arc::clone(&deps.is_seen)),
            deps,
        }
    }

    /// The bridge the manager retires on a switch; the app opens its streams on it.
    pub fn bridge(&self) -> &Arc<WsBridgeManager> {
        &self.deps.bridge
    }

    /// Bring the active connection up. Resolves once it is ready or has failed;
    /// the self-announce (local only) runs in the background after that.
    pub async fn start(&self) {
        self.start_active().await;
    }

    async fn start_active(&self) -> Option<JoinHandle<()>> {
        let _switching = self.switching.lock().await;
        let turn = self.status.begin();
        let active = self.active.read().await;
        let status = active.start().await;
        self.follow(&**active, turn, status);
        self.announce_on_ready(&**active, status)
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
        connections_of(&self.active, &self.remotes).await
    }

    async fn emit_connection_changed(&self) {
        let state = self.get_connections().await;
        self.deps.events.emit_connection_changed(&state);
    }

    pub async fn transport(&self) -> Arc<dyn Transport> {
        let active = self.active.read().await;
        self.status.watched(active.transport())
    }

    pub async fn active_connection(&self) -> ActiveConnection {
        let active = self.active.read().await;
        ActiveConnection {
            id: active.config().id.clone(),
            transport: self.status.watched(active.transport()),
        }
    }

    pub async fn shutdown(&self) {
        self.status.end();
        self.active.read().await.teardown().await;
    }
}

#[cfg(test)]
mod tests;
