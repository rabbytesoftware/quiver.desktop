use std::sync::PoisonError;

use super::{aside_name, InMemoryKeyValueStore, KeyValueStore};

pub trait RecoverableStore: KeyValueStore {
    fn keys(&self) -> Result<Vec<String>, String>;

    fn keep_spare(
        &self,
        key: &str,
    ) -> Result<(), String>;

    fn set_aside(
        &self,
        key: &str,
    ) -> Result<String, String>;

    fn was_unreadable(&self) -> bool;
}

impl RecoverableStore for InMemoryKeyValueStore {
    fn keys(&self) -> Result<Vec<String>, String> {
        let map = self.map.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(map.keys().cloned().collect())
    }

    fn keep_spare(
        &self,
        _: &str,
    ) -> Result<(), String> {
        Ok(())
    }

    fn set_aside(
        &self,
        key: &str,
    ) -> Result<String, String> {
        let mut map = self.map.lock().unwrap_or_else(PoisonError::into_inner);
        let aside = aside_name(key, |name| map.contains_key(name));
        if let Some(value) = map.remove(key) {
            map.insert(aside.clone(), value);
        }
        Ok(aside)
    }

    fn was_unreadable(&self) -> bool {
        false
    }
}
