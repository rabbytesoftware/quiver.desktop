use super::device_id::device_id;
use super::status::Tick;
use super::switch::retire_streams_and_teardown;
use super::testing::{hand_ticks, Announcing, RecordingEvents};
use super::*;
use crate::bridge::FrameSink;
use crate::local::LocalConfig;
use crate::stores::{MemorySecretStore, MemorySettingsStore, SecretStore as _};
use crate::transport::http::HttpTransport;
use crate::types::{ConnectionConfig, ConnectionKind};
use crate::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tokio::sync::mpsc::UnboundedSender;

mod announce;
mod crud;
mod switching;

struct StubConnection {
    config: ConnectionConfig,
    torn_down: Arc<AtomicBool>,
    transport: Arc<dyn Transport>,
    starts: CoreStatus,
}

impl StubConnection {
    /// `id` is what a test reads back to tell which connection is active.
    /// The transport is real but points nowhere: `switch_to` never dials,
    /// and the tests below only need `transport()` to RESOLVE — that it
    /// resolves at all, while a switch is mid-flight, is the property
    /// finding B is about.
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

    fn set_name(
        &mut self,
        name: String,
    ) {
        self.config.name = name;
    }
}

struct Harness {
    manager: ConnectionManager,
    events: Arc<RecordingEvents>,
    settings: Arc<MemorySettingsStore>,
    secrets: Arc<MemorySecretStore>,
    ticks: UnboundedSender<Tick>,
}

fn harness(
    active: Box<dyn QuiverConnection>,
    self_announce: Option<Arc<dyn SelfAnnounce>>,
) -> Harness {
    let events = Arc::new(RecordingEvents::default());
    let settings = Arc::new(MemorySettingsStore::new());
    let secrets = Arc::new(MemorySecretStore::new());
    let deps = ManagerDeps {
        local: LocalConfig::new(Some("/tmp/quiver-manager-tests"), None),
        settings: settings.clone(),
        secrets: secrets.clone(),
        events: events.clone(),
        bridge: Arc::new(WsBridgeManager::new()),
        self_announce,
    };
    let (ticks, source) = hand_ticks();
    Harness {
        manager: ConnectionManager::with_connection(active, deps, source),
        ticks,
        events,
        settings,
        secrets,
    }
}

/// A manager whose active connection is a stub, so the lock discipline can
/// be driven without a daemon. `ConnectionManager::new` would install a real
/// `LocalConnection` instead.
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

/// Records the frames a stream announced, so the test can assert on what the
/// frontend was NOT told.
struct Recorder(Arc<Mutex<Vec<String>>>);

impl FrameSink for Recorder {
    fn send(
        &self,
        frame: String,
    ) {
        self.0.lock().unwrap().push(frame)
    }
}
