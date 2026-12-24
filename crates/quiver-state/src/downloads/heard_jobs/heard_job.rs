use crate::domain::DownloadJob;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeardJob {
    pub job: DownloadJob,
    pub begun: u64,
    pub rank: u64,
}
