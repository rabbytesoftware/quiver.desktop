use serde::Deserialize;

use super::download_job::DownloadJobDto;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DownloadQueueDto {
    pub paused: bool,
    #[serde(default)]
    pub jobs: Option<Vec<DownloadJobDto>>,
}
