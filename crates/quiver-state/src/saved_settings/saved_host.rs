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
    fn users_of<'a>(
        &'a self,
        account: &'a SecretName,
    ) -> impl Iterator<Item = &'a String> {
        self.arrows
            .iter()
            .filter(|(_, saved)| saved.keychain.get(&account.variable) == Some(&account.arrow))
            .map(|(arrow, _)| arrow)
    }

    pub(super) fn is_used(
        &self,
        account: &SecretName,
    ) -> bool {
        self.users_of(account).next().is_some()
    }

    pub(super) fn is_used_by_another(
        &self,
        account: &SecretName,
    ) -> bool {
        self.users_of(account).any(|arrow| *arrow != account.arrow)
    }

    pub(super) fn next_rename(
        &self,
        host: &str,
    ) -> Option<(SecretName, SecretName)> {
        let secrets = self.arrows.iter().flat_map(|(arrow, saved)| {
            let accounts = saved.keychain.iter();
            accounts.map(move |(variable, owner)| {
                let from = SecretName::new(host, owner, variable);
                (from, SecretName::new(host, arrow, variable))
            })
        });
        secrets
            .filter(|(from, to)| from != to)
            .find(|(_, to)| !self.is_used_by_another(to))
    }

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
