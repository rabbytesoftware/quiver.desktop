use serde::Deserialize;
use serde_json::Value;

use crate::persistence::original_name;
use crate::saved_settings::{SavedHost, SavedSettings};
use crate::Error;

const UNEXPECTED_SHAPE: &str = "what is saved for this host has an unexpected shape";

pub(super) fn parse(value: &Value) -> crate::Result<SavedHost> {
    SavedHost::deserialize(value).map_err(|_| Error::SettingsFile(UNEXPECTED_SHAPE.into()))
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::saved_settings::tests::rig::*;

    #[test]
    fn an_error_never_quotes_what_is_in_the_file() {
        for entry in [
            json!("hunter2"),
            json!({"arrows": {GAME: {"values": "hunter2"}}}),
            json!({"arrows": {GAME: {"values": {"TOKEN": ["hunter2"]}}}}),
        ] {
            let rig = rig();
            rig.file.lock().insert(HOST.into(), entry);
            let told = Err(Error::SettingsFile(UNEXPECTED_SHAPE.into()));
            assert_eq!(rig.saved.read_host(HOST), told);
        }
    }
}
