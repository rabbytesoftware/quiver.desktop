use serde::{Deserialize, Serialize};

use super::ArrowStepDefinition;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArrowLifecycle {
    pub install: Vec<ArrowStepDefinition>,
    pub update: Vec<ArrowStepDefinition>,
    pub execute: Vec<ArrowStepDefinition>,
    pub stop: Vec<ArrowStepDefinition>,
    pub uninstall: Vec<ArrowStepDefinition>,
}
