use crate::domain::{ConnectionConfig, LOCAL_CONNECTION_ID};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionState {
    pub connections: Vec<ConnectionConfig>,
    pub active_id: String,
}

impl ConnectionState {
    pub fn active(&self) -> Option<&ConnectionConfig> {
        self.connections
            .iter()
            .find(|connection| connection.id == self.active_id)
    }
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self {
            connections: vec![],
            active_id: LOCAL_CONNECTION_ID.into(),
        }
    }
}
