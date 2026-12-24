use std::sync::Arc;

use crate::connection::{Backend, ConnectionsSnapshot};
use crate::domain::ConnectionConfig;
use crate::queries::Host;

#[derive(Clone)]
pub(super) struct HostLink {
    backend: Arc<dyn Backend>,
    host: Host,
    id: String,
    connection: Option<ConnectionConfig>,
}

async fn read_platform(
    backend: Arc<dyn Backend>,
    host: Host,
    connection: ConnectionConfig,
) {
    match backend.get_platform().await {
        Ok(own) => host.read_platform(&connection, &own).await,
        Err(err) => log::error!("host: this computer's platform is unknown: {err}"),
    }
}

impl HostLink {
    pub(super) fn to_active(
        backend: Arc<dyn Backend>,
        host: Host,
        snapshot: &ConnectionsSnapshot,
    ) -> Self {
        let id = snapshot.active_id.clone();
        let connection = snapshot
            .connections
            .iter()
            .find(|connection| connection.id == id)
            .cloned();
        Self {
            backend,
            host,
            id,
            connection,
        }
    }

    pub(super) fn connect(&self) {
        self.host.connect(&self.id);
        if let Some(connection) = self.connection.clone() {
            let (backend, host) = (self.backend.clone(), self.host.clone());
            tokio::spawn(read_platform(backend, host, connection));
        }
    }
}
