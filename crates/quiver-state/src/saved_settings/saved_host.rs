use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{SavedArrow, SecretName, UnsavedValues};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedHost {
    pub arrows: BTreeMap<String, SavedArrow>,
    pub to_delete: BTreeSet<SecretName>,
    pub library: BTreeSet<String>,
    pub held: BTreeSet<String>,
    pub finished_switches: BTreeSet<String>,
    pub being_removed: bool,
}

impl SavedHost {
    pub(super) fn has_values(
        &self,
        unsaved: &UnsavedValues,
        host: &str,
        arrow: &str,
    ) -> bool {
        let in_file = self.arrows.get(arrow).is_some_and(SavedArrow::has_values);
        in_file || unsaved.has(host, arrow)
    }

    pub(super) fn mark_not_saved(
        &mut self,
        name: &SecretName,
    ) {
        let arrow = self.arrows.entry(name.arrow.clone()).or_default();
        arrow.not_saved.insert(name.variable.clone());
    }

    pub(super) fn take_mark_off(
        &mut self,
        name: &SecretName,
    ) {
        if let Some(arrow) = self.arrows.get_mut(&name.arrow) {
            arrow.not_saved.remove(&name.variable);
        }
    }

    pub(super) fn put(
        &mut self,
        name: &SecretName,
        value: &str,
    ) {
        let arrow = self.arrows.entry(name.arrow.clone()).or_default();
        arrow.values.insert(name.variable.clone(), value.into());
        arrow.values.retain(|_, value| !value.is_empty());
        arrow.not_saved.remove(&name.variable);
        let Some(account) = arrow.accounts.remove(&name.variable) else {
            return;
        };
        self.to_delete.insert(name.in_account(&account));
    }
}
