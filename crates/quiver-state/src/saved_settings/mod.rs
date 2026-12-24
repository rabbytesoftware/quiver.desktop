mod consents;
mod keychain;
mod library;
#[cfg(any(test, feature = "testing"))]
mod memory_file;
mod moving;
mod removed_host;
mod run_plan;
mod save_outcome;
mod saved_arrow;
mod saved_host;
mod sensitive;
mod settings_file;
mod unsaved_value;
mod unsaved_values;
mod writing;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[cfg(any(test, feature = "testing"))]
pub use keychain::MemorySecrets;
pub use keychain::{SecretName, Secrets};
#[cfg(any(test, feature = "testing"))]
pub use memory_file::MemorySettingsFile;
pub use save_outcome::SaveOutcome;
pub use saved_arrow::SavedArrow;
pub use saved_host::SavedHost;
pub use sensitive::is_sensitive;
pub use settings_file::SettingsFile;
pub use unsaved_values::UnsavedValues;

use self::keychain::{CleaningQueue, Readings};
use self::writing::Writing;
use crate::arrow_details::variable_form::validate;
use crate::domain::ArrowVariable;
use crate::observable::Store;
use crate::Error;

const NOTHING: &str = "";

#[derive(Clone)]
pub struct SavedSettings {
    file: Arc<dyn SettingsFile>,
    secrets: Arc<dyn Secrets>,
    writing: Arc<Mutex<Writing>>,
    unsaved: Store<UnsavedValues>,
    readings: Readings,
    cleaning: CleaningQueue,
}

#[cfg(any(test, feature = "testing"))]
pub fn in_memory_settings() -> SavedSettings {
    SavedSettings::new(
        Arc::new(MemorySettingsFile::default()),
        Arc::new(MemorySecrets::default()),
    )
}

fn hold<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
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
            unsaved: Store::default(),
            readings: Readings::default(),
            cleaning: CleaningQueue::default(),
        }
    }

    pub fn store(&self) -> &Store<UnsavedValues> {
        &self.unsaved
    }

    fn read_host(
        &self,
        host: &str,
    ) -> crate::Result<SavedHost> {
        let Some(value) = self.file.read(host).map_err(Error::SettingsFile)? else {
            return Ok(SavedHost::default());
        };
        serde_json::from_value(value).map_err(|err| Error::SettingsFile(err.to_string()))
    }

    fn write_host(
        &self,
        host: &str,
        saved: SavedHost,
    ) -> crate::Result<()> {
        if saved == SavedHost::default() {
            return self.file.remove(host).map_err(Error::SettingsFile);
        }
        let value =
            serde_json::to_value(saved).map_err(|err| Error::SettingsFile(err.to_string()))?;
        self.file.write(host, value).map_err(Error::SettingsFile)
    }

    fn apply(
        &self,
        _writing: &MutexGuard<'_, Writing>,
        host: &str,
        change: impl FnOnce(&mut SavedHost, &mut UnsavedValues),
    ) -> crate::Result<()> {
        let before = (self.read_host(host)?, self.unsaved.snapshot());
        let (mut saved, mut unsaved) = before.clone();
        change(&mut saved, &mut unsaved);
        saved.arrows.retain(|_, arrow| arrow.is_worth_keeping());
        if saved == before.0 && unsaved == before.1 {
            return Ok(());
        }
        if saved != before.0 {
            self.write_host(host, saved)?;
        }
        self.unsaved.set(unsaved);
        Ok(())
    }

    fn change_if_listed(
        &self,
        writing: &MutexGuard<'_, Writing>,
        host: &str,
        change: impl FnOnce(&mut SavedHost, &mut UnsavedValues),
    ) -> crate::Result<()> {
        match writing.removed_hosts.contains(host) {
            true => Err(Error::HostChanged),
            false => self.apply(writing, host, change),
        }
    }

    fn change(
        &self,
        host: &str,
        change: impl FnOnce(&mut SavedHost, &mut UnsavedValues),
    ) -> crate::Result<()> {
        self.change_if_listed(&hold(&self.writing), host, change)
    }

    fn change_host(
        &self,
        host: &str,
        change: impl FnOnce(&mut SavedHost),
    ) -> crate::Result<()> {
        self.change(host, |saved, _| change(saved))
    }

    fn change_arrow(
        &self,
        host: &str,
        arrow: &str,
        change: impl FnOnce(&mut SavedArrow),
    ) -> crate::Result<()> {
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

    fn put(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<()> {
        self.change(&name.host, |saved, unsaved| {
            unsaved.remove(name);
            saved.put(name, value);
        })
    }

    pub async fn save(
        &self,
        host: &str,
        arrow: &str,
        variable: &ArrowVariable,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        if let Some(invalid) = validate(variable, value) {
            return Err(Error::InvalidValue(invalid));
        }
        let name = SecretName::new(host, arrow, &variable.name);
        if is_sensitive(variable) && !value.is_empty() {
            return self.store_secret(&name, value).await;
        }
        self.put(&name, value)?;
        drop(self.clean_up(host));
        Ok(SaveOutcome::Saved)
    }
}

#[cfg(test)]
mod tests;
