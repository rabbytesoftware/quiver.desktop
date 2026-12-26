use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct DiscoveryProviderDto {
    pub host: String,
    pub ok: bool,
    pub returned: u32,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub retry_after: Option<u32>,
}
