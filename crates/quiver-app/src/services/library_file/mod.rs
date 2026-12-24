mod files;
#[cfg(test)]
mod tests;

use std::path::Path;

use quiver_state::persistence::{KeyValueStore, RecoverableStore};

use self::files::Files;

pub struct LibraryFile {
    files: Result<Files, String>,
}

impl LibraryFile {
    pub fn open(path: &Path) -> Self {
        Self {
            files: Files::open(path),
        }
    }

    fn files(&self) -> Result<&Files, String> {
        self.files.as_ref().map_err(Clone::clone)
    }
}

impl KeyValueStore for LibraryFile {
    fn get(
        &self,
        key: &str,
    ) -> Result<Option<String>, String> {
        self.files()?
            .library
            .get(key)
            .map_err(|err| err.to_string())
    }

    fn set(
        &self,
        key: &str,
        value: &str,
    ) -> Result<(), String> {
        self.files()?.set(key, value)
    }
}

impl RecoverableStore for LibraryFile {
    fn set_aside(
        &self,
        key: &str,
    ) -> Result<String, String> {
        self.files()?.set_aside(key).map_err(|err| err.to_string())
    }
}
