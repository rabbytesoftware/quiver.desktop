use serde::{Deserialize, Serialize};

use crate::domain::arrow::{ArrowOrigin, InferenceConfidence};
use crate::domain::extension::{AcceptedType, Extends};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionArrow {
    pub namespace: String,
    pub version: Option<String>,
    pub resolved: bool,
    pub name: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
    pub origin: Option<ArrowOrigin>,
    pub confidence: Option<InferenceConfidence>,
    pub host_confidence: Option<InferenceConfidence>,
}
