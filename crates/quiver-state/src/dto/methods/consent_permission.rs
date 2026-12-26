use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ConsentPermissionDto {
    #[serde(rename = "type")]
    pub kind: String,
    pub arrow: String,
    #[serde(default)]
    pub ports: Option<Vec<String>>,
}
