mod announce;
mod crud;
mod harness;
mod newest_wish;
mod quitting;
mod stub_connection;
mod switching;

use super::device_id::device_id;
use super::testing::{hand_ticks, Announcing, RecordingEvents};
use super::*;
use crate::local::LocalConfig;
use crate::stores::{MemorySecretStore, MemorySettingsStore, SecretStore as _};
use crate::types::{ConnectionConfig, ConnectionKind};
use harness::Harness;
use stub_connection::StubConnection;

fn harness(
    active: Box<dyn QuiverConnection>,
    self_announce: Option<Arc<dyn SelfAnnounce>>,
) -> Harness {
    let local = LocalConnection::new(local_config());
    harness_on(active, local, self_announce)
}

fn local_config() -> LocalConfig {
    LocalConfig::new(Some("/tmp/quiver-manager-tests"), None)
}

fn harness_on(
    active: Box<dyn QuiverConnection>,
    local: LocalConnection,
    self_announce: Option<Arc<dyn SelfAnnounce>>,
) -> Harness {
    let events = Arc::new(RecordingEvents::default());
    let settings = Arc::new(MemorySettingsStore::new());
    let secrets = Arc::new(MemorySecretStore::new());
    let deps = ManagerDeps {
        local: local_config(),
        settings: settings.clone(),
        secrets: secrets.clone(),
        events: events.clone(),
        self_announce,
        is_seen: Arc::new(|| true),
    };
    let (hand, source) = hand_ticks();
    Harness {
        manager: ConnectionManager::with_connection(active, local, deps, source),
        hand,
        events,
        settings,
        secrets,
    }
}

fn manager_with(active: Box<dyn QuiverConnection>) -> ConnectionManager {
    harness(active, None).manager
}

fn knows(
    manager: &ConnectionManager,
    id: &str,
) {
    let known = StubConnection::of_kind(id, ConnectionKind::Remote, Arc::default());
    let save = |remotes: &mut Vec<ConnectionConfig>| {
        remotes.push(known.config);
        Ok(())
    };
    manager.remotes.change(save).unwrap();
}

async fn active_id(m: &ConnectionManager) -> String {
    m.active.read().await.config().id.clone()
}
