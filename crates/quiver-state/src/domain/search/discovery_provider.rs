#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryProvider {
    pub host: String,
    pub ok: bool,
    pub returned: u32,
    pub reason: Option<String>,
    pub retry_after: Option<u32>,
}
