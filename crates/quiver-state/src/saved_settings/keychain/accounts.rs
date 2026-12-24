use std::collections::BTreeSet;

use super::SecretName;
use crate::saved_settings::{SavedArrow, SavedHost};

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

    pub(in crate::saved_settings) fn is_used(
        &self,
        account: &SecretName,
    ) -> bool {
        self.users_of(account).next().is_some()
    }

    pub(in crate::saved_settings) fn is_used_by_another(
        &self,
        account: &SecretName,
    ) -> bool {
        self.users_of(account).any(|arrow| *arrow != account.arrow)
    }

    pub(in crate::saved_settings) fn next_rename(
        &self,
        host: &str,
        tried: &BTreeSet<SecretName>,
    ) -> Option<(SecretName, SecretName)> {
        let secrets = self.arrows.iter().flat_map(|(arrow, saved)| {
            let accounts = saved.keychain.iter();
            accounts.map(move |(variable, owner)| {
                let from = SecretName::new(host, owner, variable);
                (from, SecretName::new(host, arrow, variable))
            })
        });
        secrets
            .filter(|(from, to)| from != to && !tried.contains(to))
            .find(|(_, to)| !self.is_used_by_another(to))
    }

    pub(in crate::saved_settings) fn discard(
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

    pub(super) fn record_renamed(
        &mut self,
        from: &SecretName,
        to: &SecretName,
    ) {
        let arrow = self.arrows.get_mut(&to.arrow);
        let owner = arrow.and_then(|arrow| arrow.keychain.get_mut(&to.variable));
        let Some(owner) = owner.filter(|owner| **owner == from.arrow) else {
            self.to_delete.insert(to.clone());
            return;
        };
        owner.clone_from(&to.arrow);
        self.to_delete.remove(to);
        self.to_delete.insert(from.clone());
    }

    pub(super) fn record_written(
        &mut self,
        name: &SecretName,
    ) {
        self.to_delete.remove(name);
        let arrow = self.arrows.entry(name.arrow.clone()).or_default();
        arrow.values.remove(&name.variable);
        let before = arrow
            .keychain
            .insert(name.variable.clone(), name.arrow.clone());
        let Some(owner) = before.filter(|owner| *owner != name.arrow) else {
            return;
        };
        let owned = SecretName::new(&name.host, &owner, &name.variable);
        self.to_delete.insert(owned);
    }
}
