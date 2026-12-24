use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::services::arrow_windows::embedded) struct EndedDownload {
    pub from: String,
    pub written: Option<PathBuf>,
    pub is_whole: bool,
}
