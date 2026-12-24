#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadProgress {
    pub job_id: String,
    pub received: u64,
    pub total: Option<u64>,
    pub rate: u64,
    pub eta_seconds: Option<u64>,
}
