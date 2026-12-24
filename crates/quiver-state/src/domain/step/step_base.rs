use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepBase {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_on_failure: Option<bool>,
}
