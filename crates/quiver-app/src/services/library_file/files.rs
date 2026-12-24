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

fn open(path: &Path) -> Result<SettingsStore, String> {
    if is_broken(path) {
        set_file_aside(path).map_err(|err| err.to_string())?;
    }
    SettingsStore::open(path).map_err(|err| err.to_string())
}

fn fill(
    library: &SettingsStore,
    backup: &SettingsStore,
) -> quiver_platform::Result<()> {
    library.update(|entries| {
        for (host, spare) in backup.entries() {
            entries.entry(host).or_insert(spare);
        }
    })
}

impl Files {
    pub(super) fn open(path: &Path) -> Result<Self, String> {
        let library = open(path)?;
        let backup = open(&path.with_extension(BACKUP))
            .inspect_err(|err| log::error!("the library has no backup: {err}"))
            .ok();
        if let Some(backup) = &backup {
            fill(&library, backup).map_err(|err| err.to_string())?;
        }
        Ok(Self { library, backup })
    }

    pub(super) fn set(
        &self,
        host: &str,
        value: &str,
    ) -> quiver_platform::Result<()> {
        self.library.set(host, &value)?;
        self.backup
            .as_ref()
            .map_or(Ok(()), |backup| backup.set(host, &value))
    }

    fn put_aside(
        &self,
        host: &str,
        spare: Option<Value>,
    ) -> quiver_platform::Result<String> {
        let aside = aside_name(host, |name| self.library.contains(name));
        self.library.update(|entries| {
            if let Some(broken) = entries.remove(host) {
                entries.insert(aside.clone(), broken);
            }
            entries.extend(spare.map(|spare| (host.to_owned(), spare)));
        })?;
        Ok(aside)
    }

    pub(super) fn set_aside(
        &self,
        host: &str,
    ) -> quiver_platform::Result<String> {
        let Some(backup) = &self.backup else {
            return self.put_aside(host, None);
        };
        let aside = self.put_aside(host, backup.get(host)?)?;
        backup.remove(host)?;
        Ok(aside)
    }
}
