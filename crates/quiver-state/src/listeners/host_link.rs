use std::sync::Arc;

use crate::connection::{Backend, ConnectionsSnapshot};
use crate::domain::ConnectionConfig;
use crate::queries::Host;

#[derive(Clone)]
pub(super) struct HostLink {
    backend: Arc<dyn Backend>,
    host: Host,
    connection: ConnectionConfig,
}

impl HostLink {
    pub(super) fn to_active(
        backend: Arc<dyn Backend>,
        host: Host,
        snapshot: &ConnectionsSnapshot,
    ) -> Option<Self> {
        let connection = snapshot
            .connections
            .iter()
            .find(|connection| connection.id == snapshot.active_id)?
            .clone();
        Some(Self {
            backend,
            host,
            connection,
        })
    }

    async fn read_platform(self) {
        match self.backend.get_platform().await {
            Ok(own) => self.host.read_platform(&self.connection, &own).await,
            Err(err) => log::error!("host: this computer's platform is unknown: {err}"),
        }
    }

    pub(super) fn connect(&self) {
        self.host.connect(&self.connection.id);
        tokio::spawn(self.clone().read_platform());
    }
}
