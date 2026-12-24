use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::ConsentPermission;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedArrow {
    pub values: BTreeMap<String, String>,
    #[serde(alias = "keychain")]
    pub accounts: BTreeMap<String, String>,
    pub allowed: BTreeMap<String, Vec<ConsentPermission>>,
    pub switched: bool,
}

impl SavedArrow {
    pub(super) fn is_empty(&self) -> bool {
        self.values.is_empty() && self.accounts.is_empty() && self.allowed.is_empty()
    }
}
