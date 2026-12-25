use serde::Deserialize;

use crate::domain::AvailableVersion;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RecheckResult {
    #[serde(default)]
    pub available: Option<AvailableVersion>,
}
