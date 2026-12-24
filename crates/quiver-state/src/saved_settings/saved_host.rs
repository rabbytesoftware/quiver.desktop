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
}

impl SavedHost {
    pub(super) fn discard(
        &mut self,
        host: &str,
        arrow: SavedArrow,
    ) {
        let names = arrow
            .keychain
            .iter()
            .map(|(variable, owner)| SecretName::new(host, owner, variable));
        self.to_delete.extend(names);
    }
}
