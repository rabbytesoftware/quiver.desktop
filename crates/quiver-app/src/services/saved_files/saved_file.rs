use std::path::Path;

use super::backed_up_file::BackedUpFile;

pub(super) struct SavedFile {
    opened: Result<BackedUpFile, String>,
}

impl SavedFile {
    pub(super) fn open(path: &Path) -> Self {
        Self {
            opened: BackedUpFile::open(path),
        }
    }

    pub(super) fn with<T, E: ToString>(
        &self,
        act: impl FnOnce(&BackedUpFile) -> Result<T, E>,
    ) -> Result<T, String> {
        let file = self.opened.as_ref().map_err(Clone::clone)?;
        act(file).map_err(|error| error.to_string())
    }

    pub(super) fn hosts(&self) -> Result<Vec<String>, String> {
        let hosts = self.opened.as_ref().map(BackedUpFile::hosts);
        hosts.map_err(Clone::clone)
    }

    pub(super) fn was_unreadable(&self) -> bool {
        self.opened
            .as_ref()
            .map_or(true, BackedUpFile::was_unreadable)
    }
}
