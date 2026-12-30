use std::path::PathBuf;

use quiver_state::persistence::KeyValueStore;

pub struct FileKeyValue {
    store: quiver_platform::Result<quiver_platform::SettingsStore>,
}

impl FileKeyValue {
    pub fn open(path: impl Into<PathBuf>) -> Self {
        Self {
            store: quiver_platform::SettingsStore::open(path),
        }
    }
}

impl KeyValueStore for FileKeyValue {
    fn get(
        &self,
        key: &str,
    ) -> Result<Option<String>, String> {
        let store = self.store.as_ref().map_err(ToString::to_string)?;
        store.get::<String>(key).map_err(|e| e.to_string())
    }

    fn set(
        &self,
        key: &str,
        value: &str,
    ) -> Result<(), String> {
        let store = self.store.as_ref().map_err(ToString::to_string)?;
        store.set(key, &value).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_value_store_round_trips_strings_and_reports_a_bad_file() {
        let dir = tempfile::tempdir().unwrap();
        let kv = FileKeyValue::open(dir.path().join("state.json"));
        assert_eq!(kv.get("k").unwrap(), None);
        kv.set("k", "v").unwrap();
        assert_eq!(kv.get("k").unwrap().as_deref(), Some("v"));

        std::fs::write(dir.path().join("bad.json"), "nope").unwrap();
        let bad = FileKeyValue::open(dir.path().join("bad.json"));
        assert!(bad.get("k").is_err());
        assert!(bad.set("k", "v").is_err());
    }
}
