use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ping {
    pub version: String,
    pub pid: u32,
    pub frame: u64,
}
