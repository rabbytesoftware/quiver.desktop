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
    pub(super) fn has_values(&self) -> bool {
        let is_filled = !self.values.is_empty() || !self.accounts.is_empty();
        is_filled || !self.allowed.is_empty()
    }

    pub(super) fn has_value_of(
        &self,
        variable: &str,
    ) -> bool {
        self.values.contains_key(variable) || self.accounts.contains_key(variable)
    }

    pub(super) fn is_worth_keeping(&self) -> bool {
        self.has_values() || !self.not_saved.is_empty()
    }
}
