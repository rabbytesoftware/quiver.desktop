use super::device_id::device_id;
use super::testing::{hand_ticks, Announcing, Hand, RecordingEvents};
use super::*;
use crate::bridge::FrameSink;
use crate::local::LocalConfig;
use crate::stores::{MemorySecretStore, MemorySettingsStore, SecretStore as _};
use crate::transport::http::HttpTransport;
use crate::types::{ConnectionConfig, ConnectionKind};
use crate::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

mod announce;
mod crud;
mod newest_wish;
mod quitting;
mod switching;

struct StubConnection {
    config: ConnectionConfig,
    torn_down: Arc<AtomicBool>,
    transport: Arc<dyn Transport>,
    starts: CoreStatus,
}

impl StubConnection {
    fn new(
        id: &str,
        torn_down: Arc<AtomicBool>,
    ) -> Self {
        Self::of_kind(id, ConnectionKind::Local, torn_down)
    }

    fn of_kind(
        id: &str,
        kind: ConnectionKind,
        torn_down: Arc<AtomicBool>,
    ) -> Self {
        Self {
            config: ConnectionConfig {
                id: id.into(),
                name: id.into(),
                kind,
                url: None,
                api_version: "v0".into(),
            },
            torn_down,
            transport: Arc::new(HttpTransport::new("http://127.0.0.1:1", None)),
            starts: CoreStatus::Ready,
        }
    }

    fn boxed(
        id: &str,
        torn_down: Arc<AtomicBool>,
    ) -> Box<dyn QuiverConnection> {
        Box::new(Self::new(id, torn_down))
    }

    fn boxed_that_starts(starts: CoreStatus) -> Box<dyn QuiverConnection> {
        let connection = Self::new("local", Arc::default());
        Box::new(Self {
            starts,
            ..connection
        })
    }

    fn boxed_of_kind(
        id: &str,
        kind: ConnectionKind,
    ) -> Box<dyn QuiverConnection> {
        Box::new(Self::of_kind(id, kind, Arc::new(AtomicBool::new(false))))
    }
}

#[async_trait::async_trait]
impl QuiverConnection for StubConnection {
    async fn start(&self) -> CoreStatus {
        self.starts
    }

    async fn teardown(&self) {
        self.torn_down.store(true, Ordering::Relaxed);
    }

    fn transport(&self) -> Arc<dyn Transport> {
        Arc::clone(&self.transport)
    }

    fn config(&self) -> &ConnectionConfig {
        &self.config
    }
}

struct Harness {
    manager: ConnectionManager,
    events: Arc<RecordingEvents>,
    settings: Arc<MemorySettingsStore>,
    secrets: Arc<MemorySecretStore>,
    hand: Hand,
}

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
        bridge: Arc::new(WsBridgeManager::new()),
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

struct Recorder(Arc<Mutex<Vec<String>>>);

impl FrameSink for Recorder {
    fn send(
        &self,
        frame: String,
    ) {
        self.0.lock().unwrap().push(frame)
    }
}
