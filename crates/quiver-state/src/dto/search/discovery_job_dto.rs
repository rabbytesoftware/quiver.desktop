use serde::Deserialize;

use super::DiscoveryProviderDto;

#[derive(Debug, Clone, Deserialize)]
pub struct DiscoveryJobDto {
    pub job_id: String,
    #[serde(default)]
    pub status: Option<String>,
    pub query: String,
    pub found: u32,
    pub verified: u32,
    pub skipped: u32,
    #[serde(default)]
    pub providers: Option<Vec<DiscoveryProviderDto>>,
}
