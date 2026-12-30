use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowDependencyDto {
    pub namespace: String,
    #[serde(rename = "type")]
    pub dep_type: String,
}
