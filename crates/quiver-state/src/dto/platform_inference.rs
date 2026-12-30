use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlatformInferenceDto {
    pub confidence: String,
    #[serde(default)]
    pub warnings: Option<Vec<String>>,
}
