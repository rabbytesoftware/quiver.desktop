use serde::{Deserialize, Serialize};

use super::ArrowStepDefinition;
use crate::domain::ArrowState;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArrowMethod {
    pub name: String,
    pub description: String,
    pub available_in: Vec<ArrowState>,
    pub steps: Vec<ArrowStepDefinition>,
}
