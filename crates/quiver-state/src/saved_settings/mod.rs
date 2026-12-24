mod consents;
#[cfg(any(test, feature = "testing"))]
mod memory_file;
#[cfg(any(test, feature = "testing"))]
mod memory_secrets;
mod moving;
mod save_outcome;
mod saved_arrow;
mod saved_host;
mod secret_name;
mod secrets;
mod sensitive;
mod settings_error;
mod settings_file;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[cfg(any(test, feature = "testing"))]
pub use memory_file::MemorySettingsFile;
#[cfg(any(test, feature = "testing"))]
pub use memory_secrets::MemorySecrets;
pub use save_outcome::SaveOutcome;
pub use saved_arrow::SavedArrow;
pub use saved_host::SavedHost;
pub use secret_name::SecretName;
pub use secrets::Secrets;
pub use sensitive::is_sensitive;
pub use settings_error::SettingsError;
pub use settings_file::SettingsFile;

use crate::arrow_details::variable_form::validate;
use crate::domain::ArrowVariable;
use crate::observable::Store;

#[derive(Clone)]
pub struct SavedSettings {
    file: Arc<dyn SettingsFile>,
    secrets: Arc<dyn Secrets>,
    writing: Arc<Mutex<()>>,
    using_keychain: Arc<Mutex<()>>,
    for_next_run: Store<BTreeMap<SecretName, String>>,
}

#[cfg(any(test, feature = "testing"))]
pub fn in_memory_settings() -> SavedSettings {
    SavedSettings::new(
        Arc::new(MemorySettingsFile::default()),
        Arc::new(MemorySecrets::default()),
    )
}

fn hold(lock: &Mutex<()>) -> MutexGuard<'_, ()> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl SavedSettings {
    pub fn new(
        file: Arc<dyn SettingsFile>,
        secrets: Arc<dyn Secrets>,
    ) -> Self {
        Self {
            file,
            secrets,
            writing: Arc::default(),
            using_keychain: Arc::default(),
            for_next_run: Store::default(),
        }
    }

    pub fn store(&self) -> &Store<BTreeMap<SecretName, String>> {
        &self.for_next_run
    }

    fn read_host(
        &self,
        host: &str,
    ) -> Result<SavedHost, SettingsError> {
        let Some(value) = self.file.read(host).map_err(SettingsError::File)? else {
            return Ok(SavedHost::default());
        };
        serde_json::from_value(value).map_err(|err| SettingsError::File(err.to_string()))
    }

    fn change_host(
        &self,
        host: &str,
        change: impl FnOnce(&mut SavedHost),
    ) -> Result<(), SettingsError> {
        let _writing = hold(&self.writing);
        let before = self.read_host(host)?;
        let mut after = before.clone();
        change(&mut after);
        after.arrows.retain(|_, arrow| !arrow.is_empty());
        if after == before {
            return Ok(());
        }
        let value =
            serde_json::to_value(after).map_err(|err| SettingsError::File(err.to_string()))?;
        self.file.write(host, value).map_err(SettingsError::File)?;
        self.for_next_run.notify();
        Ok(())
    }

    fn change_arrow(
        &self,
        host: &str,
        arrow: &str,
        change: impl FnOnce(&mut SavedArrow),
    ) -> Result<(), SettingsError> {
        self.change_host(host, |saved| {
            change(saved.arrows.entry(arrow.to_string()).or_default());
        })
    }

    pub fn of(
        &self,
        host: &str,
        arrow: &str,
    ) -> SavedArrow {
        match self.read_host(host) {
            Ok(mut saved) => saved.arrows.remove(arrow).unwrap_or_default(),
            Err(err) => {
                log::error!("saved settings: {err}");
                SavedArrow::default()
            }
        }
    }

    pub fn save(
        &self,
        host: &str,
        arrow: &str,
        variable: &ArrowVariable,
        value: &str,
    ) -> Result<SaveOutcome, SettingsError> {
        if let Some(invalid) = validate(variable, value) {
            return Err(SettingsError::Invalid(invalid));
        }
        let name = SecretName::new(host, arrow, &variable.name);
        if is_sensitive(variable) && !value.is_empty() {
            return self.save_sensitive(&name, value);
        }
        self.save_ordinary(&name, value)?;
        self.drop_for_next_run(|kept| *kept == name);
        self.settle(host);
        Ok(SaveOutcome::Saved)
    }

    fn save_ordinary(
        &self,
        name: &SecretName,
        value: &str,
    ) -> Result<(), SettingsError> {
        self.change_host(&name.host, |saved| {
            let arrow = saved.arrows.entry(name.arrow.clone()).or_default();
            arrow.values.insert(name.variable.clone(), value.into());
            arrow.values.retain(|_, value| !value.is_empty());
            let Some(owner) = arrow.keychain.remove(&name.variable) else {
                return;
            };
            let owned = SecretName::new(&name.host, &owner, &name.variable);
            saved.to_delete.insert(owned);
        })
    }

    pub fn values_for_run(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> Result<BTreeMap<String, String>, SettingsError> {
        self.fit(host, arrow, variables)?;
        self.protect(host, arrow, variables)?;
        let saved = self
            .read_host(host)?
            .arrows
            .remove(arrow)
            .unwrap_or_default();
        let mut values = self.sensitive_values(host, arrow, &saved, variables)?;
        let ordinary = variables
            .iter()
            .filter_map(|variable| saved.values.get_key_value(&variable.name))
            .map(|(name, value)| (name.clone(), value.clone()));
        values.extend(ordinary);
        Ok(values)
    }
}

#[cfg(test)]
mod tests;
