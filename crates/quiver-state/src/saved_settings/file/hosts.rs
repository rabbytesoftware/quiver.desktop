use serde::Deserialize;
use serde_json::Value;

use crate::persistence::original_name;
use crate::saved_settings::{SavedHost, SavedSettings};
use crate::Error;

pub(super) fn parse(value: &Value) -> Result<SavedHost, String> {
    SavedHost::deserialize(value).map_err(|err| err.to_string())
}

impl SavedSettings {
    pub(in crate::saved_settings) fn hosts(&self) -> Vec<String> {
        let mut names = self.file.hosts().unwrap_or_else(|err| {
            log::warn!("saved settings: {err}");
            Vec::new()
        });
        names.retain(|name| original_name(name).is_none());
        names
    }

    pub(in crate::saved_settings) fn read_host(
        &self,
        host: &str,
    ) -> crate::Result<SavedHost> {
        let read = self.file.read(host).map_err(Error::SettingsFile)?;
        read.map_or(Ok(SavedHost::default()), |value| parse(&value))
            .map_err(Error::SettingsFile)
    }

    pub(in crate::saved_settings) fn write_host(
        &self,
        host: &str,
        saved: SavedHost,
    ) -> crate::Result<()> {
        if saved == SavedHost::default() {
            return self.file.remove(host).map_err(Error::SettingsFile);
        }
        let value =
            serde_json::to_value(saved).map_err(|err| Error::SettingsFile(err.to_string()))?;
        self.file.write(host, value).map_err(Error::SettingsFile)
    }
}
