use serde::{Deserialize, Serialize};

pub const INTERNET: &str = "internet";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentPermission {
    #[serde(rename = "type")]
    pub kind: String,
    pub arrow: String,
    #[serde(default)]
    pub ports: Vec<String>,
}
