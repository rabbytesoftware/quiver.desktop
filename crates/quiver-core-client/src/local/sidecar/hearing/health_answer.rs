use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct HealthAnswer {
    pub status: String,
    pub reason: String,
    pub started_by: Option<String>,
}
