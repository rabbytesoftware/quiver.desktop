use serde::Deserialize;

use crate::domain::ArrowState;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct InstalledVersionDto {
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(default)]
    pub resolved_ref: Option<String>,
    pub state: ArrowState,
    #[serde(default)]
    pub installed_at: Option<String>,
    #[serde(default)]
    pub last_used_at: Option<String>,
    #[serde(default)]
    pub startable: Option<bool>,
}
