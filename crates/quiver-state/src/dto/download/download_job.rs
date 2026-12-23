use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DownloadFailureDto {
    pub code: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub detail: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DownloadJobDto {
    pub id: String,
    pub namespace: String,
    pub verb: String,
    #[serde(default)]
    pub target_ref: String,
    pub stage: String,
    #[serde(default)]
    pub position: Option<u32>,
    #[serde(default)]
    pub files: u32,
    #[serde(default)]
    pub received: u64,
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(default)]
    pub queued_at: String,
    #[serde(default)]
    pub switch_to: Option<String>,
    #[serde(default)]
    pub failure: Option<DownloadFailureDto>,
    #[serde(default)]
    pub finished_at: Option<String>,
}
