use super::InferenceConfidence;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlatformInference {
    pub confidence: Option<InferenceConfidence>,
    pub warnings: Vec<String>,
}
