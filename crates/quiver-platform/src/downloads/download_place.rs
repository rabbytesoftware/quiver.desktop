use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadPlace {
    pub written: PathBuf,
    pub file: PathBuf,
}
