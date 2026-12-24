use super::SecretName;
use crate::saved_settings::{SavedArrow, SavedHost};

impl SavedHost {
    pub(super) fn is_used(
        &self,
        account: &SecretName,
    ) -> bool {
        self.arrows
            .values()
            .any(|saved| saved.keychain.get(&account.variable) == Some(&account.arrow))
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

    pub(super) fn record_written(
        &mut self,
        name: &SecretName,
        account: &SecretName,
    ) {
        self.to_delete.remove(account);
        let arrow = self.arrows.entry(name.arrow.clone()).or_default();
        arrow.values.remove(&name.variable);
        let before = arrow
            .keychain
            .insert(name.variable.clone(), account.arrow.clone());
        let replaced = before.map(|owner| SecretName::new(&name.host, &owner, &name.variable));
        self.to_delete.extend(replaced);
    }
}
