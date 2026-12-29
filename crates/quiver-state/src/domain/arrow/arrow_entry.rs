use serde::{Deserialize, Serialize};

use super::{ActiveRun, ArrowOrigin, InferenceConfidence, LastReturn};
use crate::domain::arrow_state::ArrowState;
use crate::domain::extension::{AcceptedType, Extends};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArrowEntry {
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub version: String,
    pub state: ArrowState,
    #[serde(default)]
    pub awaits_state: bool,
    pub active_run: Option<ActiveRun>,
    pub last_return: Option<LastReturn>,
    pub beside_run: Option<ActiveRun>,
    pub last_beside_return: Option<LastReturn>,
    pub last_used_at: Option<String>,
    pub origin: Option<ArrowOrigin>,
    pub confidence: Option<InferenceConfidence>,
    pub host_confidence: Option<InferenceConfidence>,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
    pub parent: Option<String>,
    pub compatible_os: Vec<String>,
    pub stars: Option<u64>,
    #[serde(default)]
    pub startable: Option<bool>,
}

impl ArrowEntry {
    pub fn can_start(&self) -> bool {
        self.startable.unwrap_or(true)
    }
}
