use indexmap::IndexMap;
use serde::Deserialize;

use super::PlatformInferenceDto;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct InferenceDto {
    #[serde(default)]
    pub generator: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default)]
    pub warnings: Option<Vec<String>>,
    #[serde(default)]
    pub platforms: Option<IndexMap<String, PlatformInferenceDto>>,
    #[serde(default)]
    pub general_warnings: Option<Vec<String>>,
}
