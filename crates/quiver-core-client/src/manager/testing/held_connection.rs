use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::Notify;

use crate::transport::http::HttpTransport;
use crate::transport::Transport;
use crate::types::{ConnectionConfig, ConnectionKind, CoreStatus, QuiverConnection};

#[derive(Clone)]
pub(in crate::manager) struct HeldConnection {
    config: ConnectionConfig,
    pub began: Arc<Notify>,
    pub go_on: Arc<Notify>,
    torn_down: Arc<AtomicBool>,
}

impl HeldConnection {
    pub fn new(id: &str) -> Self {
        Self {
            config: ConnectionConfig {
                id: id.into(),
                name: id.into(),
                kind: ConnectionKind::Remote,
                url: None,
                api_version: "v0".into(),
            },
            began: Arc::default(),
            go_on: Arc::default(),
            torn_down: Arc::default(),
        }
    }

    pub fn is_torn_down(&self) -> bool {
        self.torn_down.load(Ordering::SeqCst)
    }

    pub fn boxed(&self) -> Box<dyn QuiverConnection> {
        Box::new(self.clone())
    }
}

#[async_trait]
impl QuiverConnection for HeldConnection {
    async fn start(&self) -> CoreStatus {
        self.began.notify_one();
        self.go_on.notified().await;
        CoreStatus::Ready
    }

    async fn teardown(&self) {
        self.torn_down.store(true, Ordering::SeqCst);
    }

    fn transport(&self) -> Arc<dyn Transport> {
        Arc::new(HttpTransport::new("http://127.0.0.1:1", None))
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
