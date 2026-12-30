use super::InferenceConfidence;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AutoMade {
    pub level: Option<InferenceConfidence>,
}
