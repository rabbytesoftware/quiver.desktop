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
#[cfg(test)]
pub(crate) use sidecar::testing::{Computer, Socket};
use sidecar::SidecarManager;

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

#[cfg(test)]
impl LocalConnection {
    pub(crate) fn on(computer: &Arc<Computer>) -> Self {
        Self {
            config: default_config(),
            transport: computer.clone(),
            sidecar: computer.sidecar(),
            host: LocalConfig::new(None, None).host,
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

    async fn teardown(&self) {
        self.sidecar.reap(self.transport()).await;
    }

    async fn quit(&self) {
        self.sidecar.quit(self.transport.as_ref()).await;
    }

    fn transport(&self) -> Arc<dyn Transport> {
        Arc::clone(&self.transport)
    }

    fn config(&self) -> &ConnectionConfig {
        &self.config
    }
}
