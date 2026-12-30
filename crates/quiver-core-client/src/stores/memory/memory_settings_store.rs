use std::collections::HashMap;
use std::sync::Mutex;

use crate::stores::SettingsStore;
use crate::Result;

#[derive(Default)]
pub struct MemorySettingsStore {
    values: Mutex<HashMap<(String, String), serde_json::Value>>,
}

impl MemorySettingsStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SettingsStore for MemorySettingsStore {
    fn get(
        &self,
        file: &str,
        key: &str,
    ) -> Option<serde_json::Value> {
        self.values
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&(file.to_string(), key.to_string()))
            .cloned()
    }

    fn set(
        &self,
        file: &str,
        key: &str,
        value: serde_json::Value,
    ) -> Result<()> {
        self.values
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert((file.to_string(), key.to_string()), value);
        Ok(())
    }
}
