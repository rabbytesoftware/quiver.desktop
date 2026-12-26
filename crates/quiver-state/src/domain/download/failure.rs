use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadFailure {
    pub code: String,
    pub message: String,
    pub detail: Option<Value>,
}
