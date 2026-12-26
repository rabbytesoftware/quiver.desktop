use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::domain::ConsentPermission;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedArrow {
    pub values: BTreeMap<String, String>,
    pub accounts: BTreeMap<String, String>,
    pub not_saved: BTreeSet<String>,
    pub allowed: BTreeMap<String, Vec<ConsentPermission>>,
    pub switched: bool,
}

impl SavedArrow {
    pub(super) fn has_values(&self) -> bool {
        !self.values.is_empty() || !self.accounts.is_empty()
    }

    pub(super) fn has_value_of(
        &self,
        variable: &str,
    ) -> bool {
        self.values.contains_key(variable) || self.accounts.contains_key(variable)
    }

    pub(super) fn add_news(
        &mut self,
        other: &Self,
    ) {
        for variable in &other.not_saved {
            if !self.has_value_of(variable) {
                self.not_saved.insert(variable.clone());
            }
        }
        for (method, permissions) in &other.allowed {
            let answer = self.allowed.entry(method.clone());
            answer.or_insert_with(|| permissions.clone());
        }
    }

    pub(super) fn is_worth_keeping(&self) -> bool {
        let says_more = !self.not_saved.is_empty() || !self.allowed.is_empty();
        self.has_values() || says_more
    }
}
