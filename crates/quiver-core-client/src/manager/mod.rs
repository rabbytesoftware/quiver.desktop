//! The set of connections: local plus saved remotes, which one is active, and
//! how to switch between them without wedging the app.

mod active_connection;
mod device_id;
mod merge;
mod moved_address;
mod saved_remotes;
mod status;
mod switch;
#[cfg(test)]
mod testing;

use std::mem;
use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};
use tokio::task::JoinHandle;

use crate::bridge::WsBridgeManager;
use crate::local::{self, LocalConfig, LocalConnection};
use crate::remote::{checked_address, redeem_pairing_code, RemoteConnection};
use crate::self_announce::SelfAnnounce;
use crate::stores::{SecretStore, SettingsStore};
use crate::transport::http::HttpTransport;
use crate::transport::Transport;
use crate::types::{
    should_announce_self, ConnectionConfig, ConnectionsState, CoreStatus, EventSink,
    QuiverConnection,
};
use crate::{Error, Result};

pub use active_connection::ActiveConnection;
use device_id::device_id;
use merge::merge_connections;
use moved_address::MovedAddress;
use saved_remotes::SavedRemotes;
use status::{of_the_clock, Status, TickSource};
use switch::retire_streams_and_teardown;

const LOCAL: &str = "local";

/// The label a paired device shows up under in `quiver auth devices list` on
/// the core side -- one label for every remote this app is ever pointed at,
/// since a device id already identifies the pairing, not the connection's
/// own (purely local, user-chosen) display name.
const DEVICE_LABEL: &str = "Quiver Desktop";

/// Everything the manager needs from the application around it.
pub struct ManagerDeps {
    /// How the local daemon is reached and where its binary comes from.
    pub local: LocalConfig,
    /// Saved remote connections and the device id.
    pub settings: Arc<dyn SettingsStore>,
    /// Bearer tokens of saved remote connections.
    pub secrets: Arc<dyn SecretStore>,
    /// Receives core status and connection-changed events.
    pub events: Arc<dyn EventSink>,
    /// The WebSocket legs a switch must retire.
    pub bridge: Arc<WsBridgeManager>,
    /// Registers quiver.desktop in the Core catalog. Called for the LOCAL
    /// connection only, each time it becomes ready; never for a remote one.
    pub self_announce: Option<Arc<dyn SelfAnnounce>>,
}

pub struct ConnectionManager {
    active: Arc<RwLock<Box<dyn QuiverConnection>>>,
    switching: Arc<Mutex<()>>,
    remotes: Arc<SavedRemotes>,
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
            status: Status::new(Arc::clone(&deps.events), ticks),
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

    pub async fn get_connections(&self) -> ConnectionsState {
        connections_of(&self.active, &self.remotes).await
    }

    fn book_for(
        &self,
        id: &str,
    ) -> Arc<MovedAddress> {
        Arc::new(MovedAddress {
            id: id.to_owned(),
            active: Arc::clone(&self.active),
            switching: Arc::clone(&self.switching),
            remotes: Arc::clone(&self.remotes),
            events: Arc::clone(&self.deps.events),
        })
    }

    async fn emit_connection_changed(&self) {
        let state = self.get_connections().await;
        self.deps.events.emit_connection_changed(&state);
    }

    pub async fn add_connection(
        &self,
        name: String,
        url: String,
        code: String,
    ) -> Result<ConnectionConfig> {
        let url = checked_address(&url).await?;
        let device_id = device_id(self.deps.settings.as_ref())?;
        let pairing_probe = HttpTransport::new(url.clone(), None);
        let token = redeem_pairing_code(&pairing_probe, &code, &device_id, DEVICE_LABEL).await?;

        let id = uuid::Uuid::new_v4().to_string();
        let conn =
            RemoteConnection::new(id.clone(), name, url, token.clone(), self.book_for(&id)).await?;
        let config = conn.config().clone();

        self.deps.secrets.set(&id, &token)?;

        self.remotes.change(|configs| {
            configs.push(config.clone());
            Ok(())
        })?;

        self.emit_connection_changed().await;
        Ok(config)
    }

    pub async fn remove_connection(
        &self,
        id: &str,
    ) -> Result<()> {
        if id == LOCAL {
            return Err(Error::CannotRemoveLocal);
        }
        self.remotes.change(|configs| {
            configs.retain(|c| c.id != id);
            Ok(())
        })?;
        let _ = self.deps.secrets.delete(id);
        self.emit_connection_changed().await;
        Ok(())
    }

    pub async fn switch_connection(
        &self,
        id: &str,
    ) -> Result<()> {
        self.switch_to(self.build_connection(id))
            .await
            .map(|_announce| ())
    }

    fn put_in_place(
        &self,
        active: &mut Box<dyn QuiverConnection>,
        connection: Box<dyn QuiverConnection>,
    ) -> Result<Box<dyn QuiverConnection>> {
        let id = connection.config().id.clone();
        if id == LOCAL {
            return Ok(mem::replace(active, connection));
        }
        self.remotes
            .while_saved(&id, || mem::replace(active, connection))
    }

    async fn build_connection(
        &self,
        id: &str,
    ) -> Result<Box<dyn QuiverConnection>> {
        if id == LOCAL {
            return Ok(Box::new(LocalConnection::new(self.deps.local.clone())));
        }
        let cfg = self.remotes.find(id)?;
        let token = self.deps.secrets.get(id)?;
        let conn = RemoteConnection::new(
            cfg.id,
            cfg.name,
            cfg.url.unwrap_or_default(),
            token,
            self.book_for(id),
        )
        .await?;
        Ok(Box::new(conn))
    }

    async fn install(
        &self,
        connection: Box<dyn QuiverConnection>,
        status: CoreStatus,
    ) -> Result<Option<JoinHandle<()>>> {
        let mut active = self.active.write().await;
        let outgoing = self.put_in_place(&mut active, connection)?;
        retire_streams_and_teardown(&self.deps.bridge, outgoing.as_ref()).await;
        Ok(self.announce_on_ready(&**active, status))
    }

    async fn switch_to<F>(
        &self,
        prepare: F,
    ) -> Result<Option<JoinHandle<()>>>
    where
        F: std::future::Future<Output = Result<Box<dyn QuiverConnection>>>,
    {
        let _switching = self.switching.lock().await;
        let connection = prepare.await?;
        let before = self.status.current();
        let turn = self.status.begin();
        let status = connection.start().await;
        let installed = self.install(connection, status).await;
        if installed.is_err() {
            self.follow(&**self.active.read().await, turn, before);
            return installed;
        }
        self.emit_connection_changed().await;
        self.follow(&**self.active.read().await, turn, status);
        installed
    }

    pub async fn rename_connection(
        &self,
        id: &str,
        name: String,
    ) -> Result<()> {
        if id == LOCAL {
            return Err(Error::CannotRenameLocal);
        }
        self.remotes.change(|configs| {
            let saved = configs.iter_mut().find(|c| c.id == id);
            let saved = saved.ok_or_else(|| Error::ConnectionNotFound(id.to_string()))?;
            saved.name.clone_from(&name);
            Ok(())
        })?;
        let _switching = self.switching.lock().await;
        {
            let mut guard = self.active.write().await;
            if guard.config().id == id {
                guard.set_name(name);
            }
        }
        self.emit_connection_changed().await;
        Ok(())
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

async fn connections_of(
    active: &RwLock<Box<dyn QuiverConnection>>,
    remotes: &SavedRemotes,
) -> ConnectionsState {
    let active_config = active.read().await.config().clone();
    let active_id = active_config.id.clone();
    let connections = merge_connections(
        &active_id,
        active_config,
        local::default_config(),
        remotes.all(),
    );
    ConnectionsState {
        connections,
        active_id,
    }
}

#[cfg(test)]
mod tests;
