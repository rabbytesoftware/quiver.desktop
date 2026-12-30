use serde::{Deserialize, Serialize};

use super::DownloadState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepDownload {
    pub state: DownloadState,
    pub place: u32,
    pub received: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
}
