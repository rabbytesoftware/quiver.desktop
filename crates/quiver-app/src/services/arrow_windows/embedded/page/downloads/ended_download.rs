use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::services::arrow_windows::embedded) struct EndedDownload {
    pub written: PathBuf,
    pub is_whole: bool,
}
