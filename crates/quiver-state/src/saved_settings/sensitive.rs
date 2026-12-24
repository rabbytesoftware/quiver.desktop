use std::collections::BTreeMap;

use super::keychain::refused;
use super::{hold, SaveOutcome, SavedArrow, SavedSettings, SecretName, NOTHING};
use crate::domain::ArrowVariable;

pub fn is_sensitive(variable: &ArrowVariable) -> bool {
    variable.sensitive == Some(true)
}

impl SavedSettings {
    fn keep_for_next_run(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<()> {
        self.change_host(&name.host, |saved| {
            saved.put(name, NOTHING);
            self.for_next_run
                .update(|kept| kept.insert(name.clone(), value.into()));
        })
    }

    pub(super) fn save_sensitive(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        let using = hold(&self.using_keychain);
        if let Err(err) = self.write_secret(name, value) {
            log::warn!("saved settings: {err}");
            self.keep_for_next_run(name, value)?;
            return Ok(SaveOutcome::ForNextRun);
        }
        self.drop_for_next_run(|kept| kept == name);
        drop(using);
        self.settle(&name.host);
        Ok(SaveOutcome::Saved)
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
}
