use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::{Outcome, StepProgress};

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastReturn {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    pub method: String,
    pub outcome: Outcome,
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    #[serde(default)]
    pub steps: Vec<StepProgress>,
}

impl fmt::Debug for LastReturn {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            execution_id,
            job_id,
            method,
            outcome,
            variables,
            steps,
        } = self;
        f.debug_struct("LastReturn")
            .field("execution_id", execution_id)
            .field("job_id", job_id)
            .field("method", method)
            .field("outcome", outcome)
            .field("variables", &variables.keys())
            .field("steps", steps)
            .finish()
    }
}
