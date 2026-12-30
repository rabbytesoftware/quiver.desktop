use serde::{Deserialize, Serialize};

use super::ExposedEntry;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Exposes {
    pub cli: Vec<ExposedEntry>,
    pub desktop: Vec<ExposedEntry>,
}
