use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{SavedArrow, SecretName};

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
    pub(super) fn put(
        &mut self,
        name: &SecretName,
        value: &str,
    ) {
        let arrow = self.arrows.entry(name.arrow.clone()).or_default();
        arrow.values.insert(name.variable.clone(), value.into());
        arrow.values.retain(|_, value| !value.is_empty());
        let Some(owner) = arrow.keychain.remove(&name.variable) else {
            return;
        };
        let owned = SecretName::new(&name.host, &owner, &name.variable);
        self.to_delete.insert(owned);
    }
}
