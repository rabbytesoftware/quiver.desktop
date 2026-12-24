use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::SettingsFile;
use crate::persistence::{aside_name, original_name};

#[derive(Clone, Default)]
pub struct MemorySettingsFile {
    hosts: Arc<Mutex<BTreeMap<String, Value>>>,
}

impl MemorySettingsFile {
    pub fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Value>> {
        self.hosts.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SettingsFile for MemorySettingsFile {
    fn hosts(&self) -> Result<Vec<String>, String> {
        Ok(self.lock().keys().cloned().collect())
    }

    fn read(
        &self,
        host: &str,
    ) -> Result<Option<Value>, String> {
        Ok(self.lock().get(host).cloned())
    }

    fn write(
        &self,
        host: &str,
        value: Value,
    ) -> Result<(), String> {
        self.lock().insert(host.into(), value);
        Ok(())
    }

    fn remove(
        &self,
        host: &str,
    ) -> Result<(), String> {
        self.lock().remove(host);
        Ok(())
    }

    fn keep_spare(
        &self,
        _: &str,
    ) -> Result<(), String> {
        Ok(())
    }

    fn set_aside(
        &self,
        host: &str,
    ) -> Result<String, String> {
        let mut hosts = self.lock();
        let aside = aside_name(host, |name| hosts.contains_key(name));
        if let Some(entry) = hosts.remove(host) {
            hosts.insert(aside.clone(), entry);
        }
        Ok(aside)
    }

    fn kept_copies(&self) -> Result<Vec<String>, String> {
        let hosts = self.lock();
        let kept = hosts
            .iter()
            .filter(|(name, _)| original_name(name).is_some());
        Ok(kept.map(|(_, entry)| entry.to_string()).collect())
    }

    fn was_unreadable(&self) -> bool {
        false
    }
}
