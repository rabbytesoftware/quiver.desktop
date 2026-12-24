use std::collections::BTreeMap;
use std::path::Path;

use quiver_platform::SettingsStore;
use quiver_state::persistence::aside_name;
use serde_json::Value;

fn is_broken(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|bytes| {
        let read: Result<BTreeMap<String, Value>, _> = serde_json::from_slice(&bytes);
        read.is_err()
    })
}

fn set_file_aside(path: &Path) -> std::io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let aside = aside_name(&name, |name| path.with_file_name(name).exists());
    log::error!("{} cannot be read and is kept as {aside}", path.display());
    std::fs::rename(path, path.with_file_name(aside))
}

pub fn open_or_set_aside(path: &Path) -> Result<SettingsStore, String> {
    if is_broken(path) {
        set_file_aside(path).map_err(|err| err.to_string())?;
    }
    SettingsStore::open(path).map_err(|err| err.to_string())
}

pub fn set_key_aside(
    file: &SettingsStore,
    key: &str,
    spare: Option<Value>,
) -> quiver_platform::Result<String> {
    let aside = aside_name(key, |name| file.contains(name));
    file.update(|entries| {
        if let Some(broken) = entries.remove(key) {
            entries.insert(aside.clone(), broken);
        }
        entries.extend(spare.map(|spare| (key.to_owned(), spare)));
    })?;
    Ok(aside)
}
