use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvailableVersion {
    #[serde(rename = "ref", default)]
    pub reference: String,
    #[serde(default)]
    pub commit: String,
}
