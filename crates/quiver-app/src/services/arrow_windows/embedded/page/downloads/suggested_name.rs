#[cfg(any(test, not(target_os = "linux")))]
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::services::arrow_windows::embedded) enum SuggestedName {
    #[cfg(any(test, target_os = "linux"))]
    AsThePageGaveIt(String),
    #[cfg(any(test, not(target_os = "linux")))]
    FreeInItsFolder(PathBuf),
}
