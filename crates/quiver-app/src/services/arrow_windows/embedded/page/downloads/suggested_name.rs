#[cfg(any(test, windows))]
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::services::arrow_windows::embedded) enum SuggestedName {
    #[cfg(any(test, not(windows)))]
    AsThePageGaveIt(String),
    #[cfg(any(test, windows))]
    FreeInItsFolder(PathBuf),
}
