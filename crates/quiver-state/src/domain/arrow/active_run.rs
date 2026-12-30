use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::{ArrowSurface, StepProgress};

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveRun {
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    #[serde(default)]
    pub steps: Vec<StepProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<ArrowSurface>,
}

impl fmt::Debug for ActiveRun {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            method,
            pid,
            variables,
            steps,
            surface,
        } = self;
        f.debug_struct("ActiveRun")
            .field("method", method)
            .field("pid", pid)
            .field("variables", &variables.keys())
            .field("steps", steps)
            .field("surface", surface)
            .finish()
    }
}
