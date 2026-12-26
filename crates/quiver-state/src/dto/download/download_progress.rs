use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DownloadProgressDto {
    pub job_id: String,
    pub received: u64,
    #[serde(default)]
    pub total: Option<u64>,
    pub rate: u64,
    #[serde(default)]
    pub eta_seconds: Option<u64>,
}
