use std::sync::atomic::{AtomicBool, Ordering};

use crate::manager::*;
use crate::transport::http::HttpTransport;
use crate::types::{ConnectionConfig, ConnectionKind};

pub(super) struct StubConnection {
    pub(super) config: ConnectionConfig,
    pub(super) torn_down: Arc<AtomicBool>,
    pub(super) transport: Arc<dyn Transport>,
    pub(super) starts: CoreStatus,
}

impl StubConnection {
    pub(super) fn new(
        id: &str,
        torn_down: Arc<AtomicBool>,
    ) -> Self {
        Self::of_kind(id, ConnectionKind::Local, torn_down)
    }

    pub(super) fn of_kind(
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

    pub(super) fn boxed(
        id: &str,
        torn_down: Arc<AtomicBool>,
    ) -> Box<dyn QuiverConnection> {
        Box::new(Self::new(id, torn_down))
    }

    pub(super) fn boxed_that_starts(starts: CoreStatus) -> Box<dyn QuiverConnection> {
        let connection = Self::new("local", Arc::default());
        Box::new(Self {
            starts,
            ..connection
        })
    }

    pub(super) fn boxed_of_kind(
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
