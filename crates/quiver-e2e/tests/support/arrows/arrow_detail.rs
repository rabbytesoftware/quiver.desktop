use serde::Deserialize;

use super::active_run::ActiveRun;
use super::available_ref::AvailableRef;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ArrowDetail {
    pub namespace: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub user_installed: bool,
    pub selector_kind: Option<String>,
    pub resolved_ref: Option<String>,
    pub available: Option<AvailableRef>,
    pub active_run: Option<ActiveRun>,
}

impl ArrowDetail {
    pub fn pid(&self) -> Option<u32> {
        self.active_run.as_ref().and_then(|run| run.pid)
    }
}
