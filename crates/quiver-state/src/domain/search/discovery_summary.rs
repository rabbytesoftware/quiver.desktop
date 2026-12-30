use super::DiscoveryProvider;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoverySummary {
    pub job_id: String,
    pub query: String,
    pub found: u32,
    pub verified: u32,
    pub skipped: u32,
    pub providers: Vec<DiscoveryProvider>,
}
