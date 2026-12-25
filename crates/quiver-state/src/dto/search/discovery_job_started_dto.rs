use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct DiscoveryJobStartedDto {
    pub job_id: String,
    pub query: String,
    #[serde(default)]
    pub expires_at: String,
}
