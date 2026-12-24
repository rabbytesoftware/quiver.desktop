//! A JSON key/value file, replacing `tauri-plugin-store`.
//!
//! The file format is the plugin's: one JSON object, key to value, so the
//! `connections.json` and `device.json` an existing install already has are
//! read as they are. Every write goes to a sibling temp file and is renamed
//! over the original, so a crash mid-write leaves the old file, never half of
//! a new one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::private_file::replace_private;
use crate::{Error, Result};

/// File names the Tauri app used, under [`crate::AppPaths::data_dir`].
pub const CONNECTIONS_FILE: &str = "connections.json";
pub const DEVICE_FILE: &str = "device.json";
pub const LIBRARY_FILE: &str = "library.json";
pub const ARROW_SETTINGS_FILE: &str = "arrow-settings.json";
/// Key of this installation's pairing id inside [`DEVICE_FILE`].
pub const DEVICE_ID_KEY: &str = "device_id";

#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
    entries: Mutex<BTreeMap<String, Value>>,
    writing: Mutex<()>,
}

impl SettingsStore {
    /// Opens `path`, which may not exist yet (an empty store). A file that is
    /// not a JSON object is an error rather than being silently replaced.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let entries = match std::fs::read_to_string(&path) {
            Ok(text) if text.trim().is_empty() => BTreeMap::new(),
            Ok(text) => serde_json::from_str(&text).map_err(|source| Error::Json {
                path: path.clone(),
                source,
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(source) => return Err(Error::Io { path, source }),
        };
        Ok(Self {
            path,
            entries: Mutex::new(entries),
            writing: Mutex::default(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Value>> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The value at `key`; `None` when absent. A value of the wrong shape is
    /// an error.
    pub fn get<T: DeserializeOwned>(
        &self,
        key: &str,
    ) -> Result<Option<T>> {
        let Some(value) = self.lock().get(key).cloned() else {
            return Ok(None);
        };
        serde_json::from_value(value)
            .map(Some)
            .map_err(|source| Error::Value {
                key: key.to_owned(),
                source,
            })
    }

    /// Like [`Self::get`], but a missing or unreadable value is `None`, which
    /// is how the Tauri app treated its saved connections.
    pub fn get_or_none<T: DeserializeOwned>(
        &self,
        key: &str,
    ) -> Option<T> {
        self.get(key).ok().flatten()
    }

    pub fn update(
        &self,
        change: impl FnOnce(&mut BTreeMap<String, Value>),
    ) -> Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.entries();
        let mut changed = before.clone();
        change(&mut changed);
        if changed == before {
            return Ok(());
        }
        self.write(&changed)?;
        *self.lock() = changed;
        Ok(())
    }

    pub fn set<T: Serialize>(
        &self,
        key: &str,
        value: &T,
    ) -> Result<()> {
        let value = serde_json::to_value(value).map_err(|source| Error::Value {
            key: key.to_owned(),
            source,
        })?;
        self.update(|entries| drop(entries.insert(key.to_owned(), value)))
    }

    pub fn entries(&self) -> BTreeMap<String, Value> {
        self.lock().clone()
    }

    pub fn keys(&self) -> Vec<String> {
        self.lock().keys().cloned().collect()
    }

    pub fn remove(
        &self,
        key: &str,
    ) -> Result<bool> {
        let existed = self.contains(key);
        self.update(|entries| drop(entries.remove(key)))?;
        Ok(existed)
    }

    pub fn contains(
        &self,
        key: &str,
    ) -> bool {
        self.lock().contains_key(key)
    }

    fn write(
        &self,
        entries: &BTreeMap<String, Value>,
    ) -> Result<()> {
        let io = |source| Error::Io {
            path: self.path.clone(),
            source,
        };
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        let text = serde_json::to_string_pretty(entries).map_err(|source| Error::Json {
            path: self.path.clone(),
            source,
        })?;
        replace_private(&self.path, &text).map_err(io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reader_never_waits_for_a_change_that_is_being_written() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path().join("s.json")).unwrap();
        store.set("before", &1).unwrap();
        let mut seen = Vec::new();
        store
            .update(|entries| {
                entries.insert("after".into(), Value::from(2));
                seen = store.keys();
            })
            .unwrap();
        assert_eq!(seen, ["before"]);
        assert_eq!(store.keys(), ["after", "before"]);
    }

    #[test]
    fn a_missing_file_is_an_empty_store() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path().join("none.json")).unwrap();
        assert_eq!(store.get::<String>("k").unwrap(), None);
    }

    #[test]
    fn values_round_trip_through_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/s.json");
        let store = SettingsStore::open(&path).unwrap();
        store.set("device_id", &"abc").unwrap();
        store.set("list", &vec![1, 2, 3]).unwrap();

        let reopened = SettingsStore::open(&path).unwrap();
        assert_eq!(
            reopened.get::<String>("device_id").unwrap().as_deref(),
            Some("abc")
        );
        assert_eq!(
            reopened.get::<Vec<i32>>("list").unwrap(),
            Some(vec![1, 2, 3])
        );
        assert!(!dir.path().join("nested/s.json.tmp").exists());
    }

    /// The format an install made by the Tauri build already has on disk.
    #[test]
    fn a_file_written_by_tauri_plugin_store_is_read_as_is() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DEVICE_FILE);
        std::fs::write(&path, r#"{"device_id":"7d1f"}"#).unwrap();
        let store = SettingsStore::open(&path).unwrap();
        assert_eq!(
            store.get::<String>(DEVICE_ID_KEY).unwrap().as_deref(),
            Some("7d1f")
        );
    }

    #[test]
    fn a_corrupt_file_is_an_error_not_a_silent_reset() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.json");
        std::fs::write(&path, "{not json").unwrap();
        assert!(matches!(
            SettingsStore::open(&path),
            Err(Error::Json { .. })
        ));
    }

    #[test]
    fn a_value_of_the_wrong_shape_is_an_error_or_none() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path().join("s.json")).unwrap();
        store.set("k", &"text").unwrap();
        assert!(matches!(
            store.get::<Vec<i32>>("k"),
            Err(Error::Value { .. })
        ));
        assert_eq!(store.get_or_none::<Vec<i32>>("k"), None);
    }

    #[test]
    fn the_library_file_keeps_one_value_for_each_host() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LIBRARY_FILE);
        let store = SettingsStore::open(&path).unwrap();
        store.set("local", &"a").unwrap();
        store.set("home-lab", &"b").unwrap();

        let written: BTreeMap<String, String> =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            written,
            BTreeMap::from([
                ("local".to_owned(), "a".to_owned()),
                ("home-lab".to_owned(), "b".to_owned()),
            ])
        );
    }

    #[test]
    fn a_value_that_could_not_be_written_is_written_the_next_time() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LIBRARY_FILE);
        let store = SettingsStore::open(&path).unwrap();
        store.set("local", &"a").unwrap();
        let in_the_way = dir.path().join("library.json.tmp");
        std::fs::create_dir(&in_the_way).unwrap();
        assert!(matches!(store.set("local", &"b"), Err(Error::Io { .. })));
        assert_eq!(store.get::<String>("local").unwrap().as_deref(), Some("a"));
        std::fs::remove_dir(&in_the_way).unwrap();
        store.set("local", &"b").unwrap();
        let written = SettingsStore::open(&path).unwrap();
        assert_eq!(
            written.entries(),
            BTreeMap::from([("local".to_owned(), "b".into())])
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_saved_file_is_readable_by_its_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.json");
        let store = SettingsStore::open(&path).unwrap();
        store.set("a", &1).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn remove_deletes_the_key_from_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.json");
        let store = SettingsStore::open(&path).unwrap();
        store.set("a", &1).unwrap();
        assert_eq!(store.keys(), ["a"]);
        assert!(store.remove("a").unwrap());
        assert!(!store.remove("a").unwrap());
        assert_eq!(
            SettingsStore::open(&path).unwrap().get::<i32>("a").unwrap(),
            None
        );
    }
}
