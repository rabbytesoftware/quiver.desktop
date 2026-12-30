use crate::domain::{DownloadVerb, LastReturn};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndedRun {
    pub row: String,
    pub verb: DownloadVerb,
    pub version: String,
    pub size: u64,
    pub ended_at: i64,
    pub last: LastReturn,
}
