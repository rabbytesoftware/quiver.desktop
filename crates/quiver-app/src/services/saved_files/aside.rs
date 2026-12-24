use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use quiver_platform::{keep_private, SettingsStore};
use quiver_state::persistence::{aside_name, original_name};
use serde_json::Value;

use super::found::Found;

const UTF16_FILLER: u8 = 0;

fn is_damaged(bytes: &[u8]) -> bool {
    let read: Result<BTreeMap<String, Value>, _> = serde_json::from_slice(bytes);
    read.is_err()
}

fn find(path: &Path) -> io::Result<Found> {
    match std::fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Found::Nothing),
        Err(error) => Err(error),
        Ok(bytes) if is_damaged(&bytes) => Ok(Found::Damaged),
        Ok(_) => Ok(Found::Readable),
    }
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn set_file_aside(path: &Path) -> io::Result<()> {
    let aside = aside_name(&name_of(path), |name| path.with_file_name(name).exists());
    log::error!("{} cannot be read and is kept as {aside}", path.display());
    std::fs::rename(path, path.with_file_name(aside))
}

fn keep_from_others(path: &Path) {
    if !path.is_file() {
        return;
    }
    if let Err(err) = keep_private(path) {
        log::warn!("others may read {}: {err}", path.display());
    }
}

pub(super) fn open_or_set_aside(path: &Path) -> Result<(SettingsStore, Found), String> {
    keep_from_others(path);
    let found = find(path).map_err(|err| format!("{}: {err}", path.display()))?;
    if found == Found::Damaged {
        set_file_aside(path).map_err(|err| err.to_string())?;
    }
    let store = SettingsStore::open(path).map_err(|err| err.to_string())?;
    Ok((store, found))
}

pub(super) fn set_key_aside(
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

fn files_beside(path: &Path) -> io::Result<Vec<PathBuf>> {
    let folder = path.parent().unwrap_or(path);
    match std::fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        found => found?.map(|entry| Ok(entry?.path())).collect(),
    }
}

fn read_text(path: &Path) -> io::Result<String> {
    let mut bytes = std::fs::read(path)?;
    bytes.retain(|byte| *byte != UTF16_FILLER);
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub(super) fn texts_set_aside(path: &Path) -> io::Result<Vec<String>> {
    let original = name_of(path);
    files_beside(path)?
        .into_iter()
        .filter(|found| original_name(&name_of(found)) == Some(&original))
        .map(|found| read_text(&found))
        .collect()
}
