use super::SearchProvenance;
use crate::domain::arrow::{ArrowOrigin, InferenceConfidence};
use crate::domain::extension::{AcceptedType, Extends};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchEntry {
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub versions: Vec<String>,
    pub compatible_os: Vec<String>,
    pub provenance: Option<SearchProvenance>,
    pub installed: bool,
    pub known: bool,
    pub stars: Option<u64>,
    pub source: Option<String>,
    pub origin: Option<ArrowOrigin>,
    pub confidence: Option<InferenceConfidence>,
    pub host_confidence: Option<InferenceConfidence>,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
}
