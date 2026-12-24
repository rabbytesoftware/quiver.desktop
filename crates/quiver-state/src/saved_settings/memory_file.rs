use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::SettingsFile;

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
}
