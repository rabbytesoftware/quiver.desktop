use serde::{Deserialize, Serialize};

use super::PortProtocol;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrowPort {
    pub name: String,
    pub protocol: PortProtocol,
    pub default: u32,
    pub required: bool,
}
