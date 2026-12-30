use crate::domain::{ConnectionKind, ConnectionStatus};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostTab {
    pub id: String,
    pub name: String,
    pub kind: ConnectionKind,
    pub status: Option<ConnectionStatus>,
}

impl HostTab {
    pub fn is_current(&self) -> bool {
        self.status.is_some()
    }
}
