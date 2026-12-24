use std::sync::Arc;

use quiver_core_client::transport::Transport;
use quiver_core_client::{ActiveConnection, ConnectionManager};

#[derive(Clone)]
pub(super) enum Route {
    Active(Arc<ConnectionManager>),
    Fixed(ActiveConnection),
}

impl Route {
    pub(super) async fn connection(&self) -> ActiveConnection {
        match self {
            Self::Active(manager) => manager.active_connection().await,
            Self::Fixed(connection) => connection.clone(),
        }
    }

    pub(super) async fn transport(&self) -> Arc<dyn Transport> {
        self.connection().await.transport
    }
}
