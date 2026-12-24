use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::SettingsFile;

type Event = Box<dyn FnOnce() + Send>;

#[derive(Clone, Default)]
pub struct MemorySettingsFile {
    hosts: Arc<Mutex<BTreeMap<String, Value>>>,
    event: Arc<Mutex<Option<Event>>>,
}

impl MemorySettingsFile {
    pub fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Value>> {
        self.hosts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn before_next_write(
        &self,
        event: impl FnOnce() + Send + 'static,
    ) {
        *self.event() = Some(Box::new(event));
    }

    fn event(&self) -> MutexGuard<'_, Option<Event>> {
        self.event.lock().unwrap_or_else(PoisonError::into_inner)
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
        let event = self.event().take();
        if let Some(event) = event {
            event();
        }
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
