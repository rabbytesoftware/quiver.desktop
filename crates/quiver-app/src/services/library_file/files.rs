use std::path::Path;

use quiver_platform::SettingsStore;
use quiver_state::persistence::aside_name;
use serde_json::{Map, Value};

const BACKUP: &str = "backup.json";

pub(super) struct Files {
    pub(super) library: SettingsStore,
    backup: Option<SettingsStore>,
}

fn is_broken(path: &Path) -> bool {
    std::fs::read(path)
        .is_ok_and(|bytes| serde_json::from_slice::<Map<String, Value>>(&bytes).is_err())
}

fn set_file_aside(path: &Path) -> std::io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let aside = aside_name(&name, |name| path.with_file_name(name).exists());
    log::error!("{} cannot be read and is kept as {aside}", path.display());
    std::fs::rename(path, path.with_file_name(aside))
}

fn open_backup(path: &Path) -> Result<SettingsStore, String> {
    if is_broken(path) {
        set_file_aside(path).map_err(|err| err.to_string())?;
    }
    SettingsStore::open(path).map_err(|err| err.to_string())
}

fn restore(
    path: &Path,
    backup: &Path,
) -> std::io::Result<()> {
    if is_broken(path) {
        set_file_aside(path)?;
    }
    if !path.exists() && backup.exists() {
        std::fs::copy(backup, path)?;
    }
    Ok(())
}

fn write(
    store: &SettingsStore,
    key: &str,
    value: &str,
) -> Result<(), String> {
    let kept: Option<String> = store.get_or_none(key);
    if kept.as_deref() == Some(value) {
        return Ok(());
    }
    store.set(key, &value).map_err(|err| err.to_string())
}

impl Files {
    pub(super) fn open(path: &Path) -> Result<Self, String> {
        let backup_path = path.with_extension(BACKUP);
        let backup = open_backup(&backup_path)
            .inspect_err(|err| log::error!("the library has no backup: {err}"))
            .ok();
        restore(path, &backup_path).map_err(|err| err.to_string())?;
        let library = SettingsStore::open(path).map_err(|err| err.to_string())?;
        Ok(Self { library, backup })
    }

    pub(super) fn set(
        &self,
        key: &str,
        value: &str,
    ) -> Result<(), String> {
        write(&self.library, key, value)?;
        self.backup
            .as_ref()
            .map_or(Ok(()), |backup| write(backup, key, value))
    }

    fn restore_value(
        &self,
        key: &str,
    ) -> quiver_platform::Result<()> {
        let Some(backup) = &self.backup else {
            return Ok(());
        };
        if let Some(value) = backup.get::<Value>(key)? {
            self.library.set(key, &value)?;
            backup.remove(key)?;
        }
        Ok(())
    }

    pub(super) fn set_aside(
        &self,
        key: &str,
    ) -> quiver_platform::Result<String> {
        let aside = aside_name(key, |name| self.library.contains(name));
        self.library.rename(key, &aside)?;
        self.restore_value(key)?;
        Ok(aside)
    }
}
