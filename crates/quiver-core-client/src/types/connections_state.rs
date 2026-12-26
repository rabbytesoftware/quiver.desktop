use serde::{Deserialize, Serialize};

use super::ConnectionConfig;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConnectionsState {
    pub connections: Vec<ConnectionConfig>,
    pub active_id: String,
}
