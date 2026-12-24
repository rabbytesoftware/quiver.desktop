//! Saved connections and the device id, kept in the host's settings store.

use std::sync::{Mutex, PoisonError};

use crate::stores::SettingsStore;
use crate::types::ConnectionConfig;
use crate::Result;

const CONNECTIONS_STORE: &str = "connections.json";
const STORE_KEY: &str = "connections";
const DEVICE_STORE: &str = "device.json";
const DEVICE_ID_KEY: &str = "device_id";

static CHANGING: Mutex<()> = Mutex::new(());

pub(super) fn load_remote_configs(settings: &dyn SettingsStore) -> Vec<ConnectionConfig> {
    let Some(value) = settings.get(CONNECTIONS_STORE, STORE_KEY) else {
        return vec![];
    };
    serde_json::from_value(value).unwrap_or_default()
}

pub(super) fn change_remote_configs(
    settings: &dyn SettingsStore,
    change: impl FnOnce(&mut Vec<ConnectionConfig>) -> Result<()>,
) -> Result<()> {
    let _alone = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut configs = load_remote_configs(settings);
    change(&mut configs)?;
    save_remote_configs(settings, &configs)
}

fn save_remote_configs(
    settings: &dyn SettingsStore,
    configs: &[ConnectionConfig],
) -> Result<()> {
    let value = serde_json::to_value(configs).map_err(|e| crate::Error::Settings(e.to_string()))?;
    settings.set(CONNECTIONS_STORE, STORE_KEY, value)
}

pub(super) fn saved_address(
    settings: &dyn SettingsStore,
    id: &str,
) -> Option<String> {
    let mut configs = load_remote_configs(settings).into_iter();
    configs.find(|config| config.id == id)?.url
}

pub(super) fn save_address(
    settings: &dyn SettingsStore,
    id: &str,
    address: &str,
) -> Result<()> {
    change_remote_configs(settings, |configs| {
        for config in configs.iter_mut().filter(|config| config.id == id) {
            config.url = Some(address.to_owned());
        }
        Ok(())
    })
}

/// This installation's stable device-pairing id -- minted once, on first
/// use, and persisted so every pairing this app ever performs (across every
/// remote it is ever pointed at) is attributed to the same device, letting
/// an operator find and revoke it as one thing via `quiver auth devices
/// list` rather than once per connection.
pub(super) fn device_id(settings: &dyn SettingsStore) -> Result<String> {
    if let Some(id) = settings
        .get(DEVICE_STORE, DEVICE_ID_KEY)
        .and_then(|v| v.as_str().map(str::to_string))
    {
        return Ok(id);
    }
    let id = uuid::Uuid::new_v4().to_string();
    settings.set(
        DEVICE_STORE,
        DEVICE_ID_KEY,
        serde_json::Value::String(id.clone()),
    )?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;
    use crate::local::default_config;
    use crate::stores::MemorySettingsStore;

    const CHANGES: usize = 32;

    #[test]
    fn changes_made_at_the_same_time_are_all_kept() {
        let settings = MemorySettingsStore::new();
        thread::scope(|scope| {
            for _ in 0..CHANGES {
                scope.spawn(|| {
                    change_remote_configs(&settings, |configs| {
                        configs.push(default_config());
                        Ok(())
                    })
                    .unwrap();
                });
            }
        });
        let saved = load_remote_configs(&settings);
        assert_eq!(saved, vec![default_config(); CHANGES]);
    }
}
