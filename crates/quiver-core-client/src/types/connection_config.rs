use serde::{Deserialize, Serialize};

use super::ConnectionKind;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConnectionConfig {
    pub id: String,
    pub name: String,
    pub kind: ConnectionKind,
    pub url: Option<String>,
    pub api_version: String,
}
