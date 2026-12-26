mod config;
mod host;
mod sidecar;
mod starter_id;

use std::sync::Arc;

use async_trait::async_trait;

use crate::transport::Transport;
use crate::types::{ConnectionConfig, ConnectionKind, CoreStatus, QuiverConnection};

pub use config::LocalConfig;
pub use host::LocalHost;
#[cfg(test)]
pub(crate) use sidecar::testing::{Computer, Socket};
use sidecar::SidecarManager;
pub(crate) use starter_id::StarterId;

pub(crate) fn default_config() -> ConnectionConfig {
    ConnectionConfig {
        id: "local".into(),
        name: "Local".into(),
        kind: ConnectionKind::Local,
        url: None,
        api_version: "v0".into(),
    }
}

#[derive(Clone)]
pub struct LocalConnection {
    config: ConnectionConfig,
    sidecar: SidecarManager,
    host: LocalHost,
}

impl LocalConnection {
    pub fn new(config: LocalConfig) -> Self {
        let host = config.host.clone();
        Self {
            config: default_config(),
            sidecar: SidecarManager::new(config),
            host,
        }
    }
}

#[cfg(test)]
impl LocalConnection {
    pub(crate) fn on(computer: &Arc<Computer>) -> Self {
        Self {
            config: default_config(),
            sidecar: computer.sidecar(),
            host: LocalConfig::new(None, None).host,
        }
    }
}

#[async_trait]
impl QuiverConnection for LocalConnection {
    async fn start(&self) -> CoreStatus {
        log::info!("[local] starting — host: {:?}", self.host);
        if let Err(error) = self.sidecar.ensure_running().await {
            log::error!("[local] sidecar did not become ready: {error}");
            return CoreStatus::Disconnected;
        }
        log::info!("[local] ready");
        CoreStatus::Ready
    }

    async fn teardown(&self) {
        self.sidecar.reap().await;
    }

    async fn quit(&self) {
        self.sidecar.quit().await;
    }

    fn transport(&self) -> Arc<dyn Transport> {
        self.sidecar.transport()
    }

    fn config(&self) -> &ConnectionConfig {
        &self.config
    }
}
