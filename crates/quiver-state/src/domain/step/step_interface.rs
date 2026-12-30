use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepInterface {
    #[serde(rename = "static", default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}
