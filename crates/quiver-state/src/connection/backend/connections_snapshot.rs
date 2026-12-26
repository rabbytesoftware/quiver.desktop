use crate::domain::ConnectionConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionsSnapshot {
    pub connections: Vec<ConnectionConfig>,
    pub active_id: String,
}
