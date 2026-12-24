use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::domain::ConsentPermission;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedArrow {
    pub values: BTreeMap<String, String>,
    #[serde(alias = "keychain")]
    pub accounts: BTreeMap<String, String>,
    pub not_saved: BTreeSet<String>,
    pub allowed: BTreeMap<String, Vec<ConsentPermission>>,
    pub switched: bool,
}

impl SavedArrow {
    pub(super) fn is_empty(&self) -> bool {
        let has_no_value = self.values.is_empty() && self.accounts.is_empty();
        has_no_value && self.not_saved.is_empty() && self.allowed.is_empty()
    }
}
