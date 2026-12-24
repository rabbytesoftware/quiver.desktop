//! The connection to the quiver.core this app spawns and supervises itself.

mod config;
mod host;
mod sidecar;

use std::sync::Arc;

use async_trait::async_trait;

use crate::transport::Transport;
use crate::types::{ConnectionConfig, ConnectionKind, CoreStatus, QuiverConnection};

pub use config::LocalConfig;
use host::transport_for;
pub use host::LocalHost;
use sidecar::SidecarManager;

/// The local connection's config as it is before anyone renames it. The
/// connection list shows this when another connection is active.
pub(crate) fn default_config() -> ConnectionConfig {
    ConnectionConfig {
        id: "local".into(),
        name: "Local".into(),
        kind: ConnectionKind::Local,
        url: None,
        api_version: "v0".into(),
    }
}

pub struct LocalConnection {
    config: ConnectionConfig,
    transport: Arc<dyn Transport>,
    sidecar: SidecarManager,
    host: LocalHost,
}

impl LocalConnection {
    pub fn new(config: LocalConfig) -> Self {
        let host = config.host.clone();
        Self {
            config: default_config(),
            transport: transport_for(&host),
            sidecar: SidecarManager::new(config),
            host,
        }
    }
}

#[async_trait]
impl QuiverConnection for LocalConnection {
    async fn start(&self) -> CoreStatus {
        log::info!("[local] starting — host: {:?}", self.host);
        if let Err(error) = self.sidecar.ensure_running(self.transport.as_ref()).await {
            log::error!("[local] sidecar did not become ready: {error}");
            return CoreStatus::Disconnected;
        }
        log::info!("[local] ready");
        CoreStatus::Ready
    }

    /// Stop the daemon this connection spawned, and only that one. See
    /// [`SidecarManager::reap`].
    async fn teardown(&self) {
        self.sidecar.reap(self.transport.as_ref()).await;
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
