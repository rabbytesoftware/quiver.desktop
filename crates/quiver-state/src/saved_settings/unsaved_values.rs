use std::collections::BTreeMap;

use super::unsaved_value::UnsavedValue;
use super::SecretName;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct UnsavedValues {
    values: BTreeMap<SecretName, UnsavedValue>,
}

impl UnsavedValues {
    #[cfg(any(test, feature = "testing"))]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub(super) fn get(
        &self,
        name: &SecretName,
    ) -> Option<&str> {
        self.values.get(name).map(|kept| kept.value.as_str())
    }

    pub(super) fn has(
        &self,
        host: &str,
        arrow: &str,
    ) -> bool {
        self.values.keys().any(|name| name.belongs_to(host, arrow))
    }

    pub(super) fn is_refused(
        &self,
        name: &SecretName,
    ) -> bool {
        let kept = self.values.get(name);
        kept.is_some_and(|kept| kept.written_to.is_none())
    }

    pub(super) fn begin(
        &mut self,
        name: &SecretName,
        value: &str,
        account: &SecretName,
    ) {
        let kept = UnsavedValue {
            value: value.into(),
            written_to: Some(account.arrow.clone()),
        };
        self.values.insert(name.clone(), kept);
    }

    pub(super) fn written_to(
        &self,
        account: &SecretName,
    ) -> Option<SecretName> {
        let is_it = |name: &SecretName, kept: &UnsavedValue| {
            name.host == account.host
                && name.variable == account.variable
                && kept.written_to.as_ref() == Some(&account.arrow)
        };
        let mut names = self.values.iter();
        names
            .find(|(name, kept)| is_it(name, kept))
            .map(|(name, _)| name.clone())
    }

    pub(super) fn refuse(
        &mut self,
        name: &SecretName,
    ) {
        if let Some(kept) = self.values.get_mut(name) {
            kept.written_to = None;
        }
    }

    pub(super) fn remove(
        &mut self,
        name: &SecretName,
    ) {
        self.values.remove(name);
    }

    pub(super) fn forget(
        &mut self,
        is_gone: impl Fn(&SecretName) -> bool,
    ) {
        self.values.retain(|name, _| !is_gone(name));
    }

    pub(super) fn used_up(
        &self,
        was_used: impl Fn(&SecretName, &str) -> bool,
    ) -> Vec<SecretName> {
        let is_over = |name: &SecretName, kept: &UnsavedValue| {
            kept.written_to.is_none() && was_used(name, &kept.value)
        };
        let values = self.values.iter();
        values
            .filter(|(name, kept)| is_over(name, kept))
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub(super) fn carry(
        &mut self,
        host: &str,
        from: &str,
        to: &str,
    ) {
        self.forget(|name| name.belongs_to(host, to));
        self.values = std::mem::take(&mut self.values)
            .into_iter()
            .map(|(name, kept)| (name.moved(host, from, to), kept))
            .collect();
    }
}
