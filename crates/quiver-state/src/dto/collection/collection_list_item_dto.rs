use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct CollectionListItemDto {
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub arrow_count: usize,
    #[serde(default)]
    pub followed: bool,
}
