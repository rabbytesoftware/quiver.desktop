use std::collections::BTreeMap;

use super::{hold, SaveOutcome, SavedArrow, SavedSettings, SecretName};
use crate::domain::ArrowVariable;
use crate::Error;

const NOTHING: &str = "";
const ACCOUNT_IN_USE: &str = "its account still has the secret of another version";

pub fn is_sensitive(variable: &ArrowVariable) -> bool {
    variable.sensitive == Some(true)
}

fn refused(
    name: &SecretName,
    message: String,
) -> Error {
    Error::Keychain {
        variable: name.variable.clone(),
        message,
    }
}

impl SavedSettings {
    fn write_secret(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<()> {
        self.rename_moved(&name.host)?;
        if self.read_host(&name.host)?.is_used_by_another(name) {
            return Err(refused(name, ACCOUNT_IN_USE.into()));
        }
        self.secrets
            .set(name, value)
            .map_err(|message| refused(name, message))
    }

    pub(super) fn save_sensitive(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        let using = hold(&self.using_keychain);
        if let Err(err) = self.write_secret(name, value) {
            log::warn!("saved settings: {err}");
            self.for_next_run
                .update(|kept| kept.insert(name.clone(), value.into()));
            self.save_ordinary(name, NOTHING)?;
            return Ok(SaveOutcome::ForNextRun);
        }
        self.record_in_keychain(name)?;
        self.drop_for_next_run(|kept| kept == name);
        drop(using);
        self.settle(&name.host);
        Ok(SaveOutcome::Saved)
    }

    fn record_in_keychain(
        &self,
        name: &SecretName,
    ) -> crate::Result<()> {
        self.change_host(&name.host, |saved| {
            saved.to_delete.remove(name);
            let arrow = saved.arrows.entry(name.arrow.clone()).or_default();
            arrow.values.remove(&name.variable);
            let before = arrow
                .keychain
                .insert(name.variable.clone(), name.arrow.clone());
            let Some(owner) = before.filter(|owner| *owner != name.arrow) else {
                return;
            };
            let owned = SecretName::new(&name.host, &owner, &name.variable);
            saved.to_delete.insert(owned);
        })
    }

    pub(super) fn protect(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> crate::Result<()> {
        let saved = self.of(host, arrow);
        let unprotected = variables
            .iter()
            .filter(|variable| is_sensitive(variable))
            .filter_map(|variable| saved.values.get_key_value(&variable.name));
        for (variable, value) in unprotected {
            self.save_sensitive(&SecretName::new(host, arrow, variable), value)?;
        }
        Ok(())
    }

    pub(super) fn drop_for_next_run(
        &self,
        matches: impl Fn(&SecretName) -> bool,
    ) {
        if !self.for_next_run.read(|kept| kept.keys().any(&matches)) {
            return;
        }
        self.for_next_run
            .update(|kept| kept.retain(|name, _| !matches(name)));
    }

    pub fn is_for_next_run(
        &self,
        name: &SecretName,
    ) -> bool {
        self.for_next_run.read(|kept| kept.contains_key(name))
    }

    pub fn run_accepted(
        &self,
        host: &str,
        arrow: &str,
        read: &[String],
    ) {
        self.drop_for_next_run(|name| {
            name.belongs_to(host, arrow) && read.contains(&name.variable)
        });
    }

    fn sensitive_value(
        &self,
        name: &SecretName,
        saved: &SavedArrow,
    ) -> crate::Result<Option<String>> {
        if let Some(value) = self.for_next_run.read(|kept| kept.get(name).cloned()) {
            return Ok(Some(value));
        }
        let Some(owner) = saved.keychain.get(&name.variable) else {
            return Ok(None);
        };
        self.secrets
            .get(&SecretName::new(&name.host, owner, &name.variable))
            .map_err(|message| refused(name, message))
    }

    pub(super) fn sensitive_values(
        &self,
        host: &str,
        arrow: &str,
        saved: &SavedArrow,
        variables: &[ArrowVariable],
    ) -> crate::Result<BTreeMap<String, String>> {
        let mut values = BTreeMap::new();
        for variable in variables {
            let name = SecretName::new(host, arrow, &variable.name);
            let Some(value) = self.sensitive_value(&name, saved)? else {
                continue;
            };
            values.insert(name.variable, value);
        }
        Ok(values)
    }

    fn delete_leftovers(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        let saved = self.read_host(host)?;
        let unused = saved.to_delete.iter().filter(|name| !saved.is_used(name));
        for name in unused {
            self.secrets
                .delete(name)
                .map_err(|message| refused(name, message))?;
            self.change_host(host, |saved| {
                saved.to_delete.remove(name);
            })?;
        }
        Ok(())
    }

    fn rename_secret(
        &self,
        from: &SecretName,
        to: &SecretName,
    ) -> crate::Result<()> {
        let value = self
            .secrets
            .get(from)
            .map_err(|message| refused(from, message))?;
        let written = match value {
            Some(value) => self.secrets.set(to, &value),
            None => self.secrets.delete(to),
        };
        written.map_err(|message| refused(to, message))?;
        self.record_in_keychain(to)
    }

    fn rename_moved(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        while let Some((from, to)) = self.read_host(host)?.next_rename(host) {
            self.rename_secret(&from, &to)?;
        }
        Ok(())
    }

    fn try_to_settle(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        self.rename_moved(host)?;
        self.delete_leftovers(host)
    }

    pub fn settle(
        &self,
        host: &str,
    ) {
        let _using = hold(&self.using_keychain);
        if let Err(err) = self.try_to_settle(host) {
            log::warn!("saved settings: the keychain is behind: {err}");
        }
    }
}
