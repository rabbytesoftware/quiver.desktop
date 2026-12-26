use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolvedAsset {
    pub tag: String,
    pub name: String,
    pub url: String,
    pub checksum: Option<String>,
}
