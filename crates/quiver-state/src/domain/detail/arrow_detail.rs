use std::collections::BTreeMap;

use super::{
    ArrowChannel, ArrowCredit, ArrowDependency, ArrowMedia, ArrowPort, ArrowVariable,
    AvailableVersion, SelectorKind,
};
use crate::domain::arrow::{ActiveRun, ArrowOrigin, InferenceConfidence, LastReturn};
use crate::domain::arrow_state::ArrowState;
use crate::domain::extension::{AcceptedType, Extends};
use crate::domain::platform_inference::PlatformInference;
use crate::domain::step::ArrowTarget;
use crate::domain::usage::Usage;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArrowDetail {
    pub origin: Option<ArrowOrigin>,
    pub confidence: Option<InferenceConfidence>,
    pub warnings: Vec<String>,
    pub platform_inferences: BTreeMap<String, PlatformInference>,
    pub general_warnings: Vec<String>,
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub license: String,
    pub url: String,
    pub tags: Vec<String>,
    pub media: ArrowMedia,
    pub maintainers: Vec<ArrowCredit>,
    pub credits: Vec<ArrowCredit>,
    pub netbridge: Vec<ArrowPort>,
    pub variables: Vec<ArrowVariable>,
    pub targets: Vec<ArrowTarget>,
    pub state: ArrowState,
    pub awaits_state: bool,
    pub user_installed: bool,
    pub installed_at: Option<String>,
    pub last_used_at: Option<String>,
    pub selector: String,
    pub selector_kind: SelectorKind,
    pub resolved_ref: String,
    pub installed_commit: String,
    pub available: Option<AvailableVersion>,
    pub outdated: bool,
    pub active_run: Option<ActiveRun>,
    pub last_return: Option<LastReturn>,
    pub beside_run: Option<ActiveRun>,
    pub last_beside_return: Option<LastReturn>,
    pub channels: Vec<ArrowChannel>,
    pub readme: Option<String>,
    pub dependencies: Vec<ArrowDependency>,
    pub dependents: Vec<String>,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
    pub parent: Option<String>,
    pub stars: Option<u64>,
    pub usage: Option<Usage>,
    pub startable: Option<bool>,
}

impl ArrowDetail {
    pub fn is_only_open(&self) -> bool {
        let run = self.active_run.as_ref();
        let is_open = run.is_some_and(ActiveRun::was_opened_by_hand);
        is_open && self.state == ArrowState::Running && self.beside_run.is_none()
    }

    pub fn has_update(&self) -> bool {
        self.state == ArrowState::Outdated || self.available.is_some()
    }
}
