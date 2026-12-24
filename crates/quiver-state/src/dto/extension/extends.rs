use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ExtendsDto {
    #[serde(rename = "extends")]
    pub namespace: String,
    pub extension_type: String,
}
