use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ExtendsDto {
    #[serde(rename = "extends")]
    pub parent: String,
    pub extension_type: String,
}
