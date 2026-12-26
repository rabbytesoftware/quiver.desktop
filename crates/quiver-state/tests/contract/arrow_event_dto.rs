use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ArrowEventDto {
    pub event: String,
    pub namespace: String,
    #[serde(default)]
    pub replaces: Option<String>,
    #[serde(default)]
    pub stars: Option<u64>,
}
