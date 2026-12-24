use super::DownloadJob;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadQueue {
    pub paused: bool,
    pub jobs: Vec<DownloadJob>,
}
