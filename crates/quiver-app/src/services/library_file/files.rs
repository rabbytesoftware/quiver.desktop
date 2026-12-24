use std::path::Path;

use quiver_platform::SettingsStore;

use crate::services::aside::{open_or_set_aside, set_key_aside};

const BACKUP: &str = "backup.json";

pub(super) struct Files {
    pub(super) library: SettingsStore,
    backup: Option<SettingsStore>,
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
        let library = open_or_set_aside(path)?;
        let backup = open_or_set_aside(&path.with_extension(BACKUP))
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

    pub(super) fn set_aside(
        &self,
        host: &str,
    ) -> quiver_platform::Result<String> {
        let Some(backup) = &self.backup else {
            return set_key_aside(&self.library, host, None);
        };
        let aside = set_key_aside(&self.library, host, backup.get(host)?)?;
        backup.remove(host)?;
        Ok(aside)
    }
}
