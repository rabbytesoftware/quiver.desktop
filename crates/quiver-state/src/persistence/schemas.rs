use serde::{Deserialize, Serialize};

use crate::domain::{AcceptedType, ArrowOrigin, Extends, InferenceConfidence};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArrowCatalogRecord {
    #[serde(rename = "connectionId")]
    pub connection_id: String,
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub version: String,
    #[serde(default)]
    pub last_used_at: Option<String>,
    #[serde(default)]
    pub origin: Option<ArrowOrigin>,
    #[serde(default)]
    pub confidence: Option<InferenceConfidence>,
    #[serde(default)]
    pub host_confidence: Option<InferenceConfidence>,
    #[serde(default)]
    pub extends: Option<Extends>,
    #[serde(default)]
    pub accepts: Vec<AcceptedType>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub compatible_os: Vec<String>,
    #[serde(default)]
    pub stars: Option<u64>,
    #[serde(default)]
    pub startable: Option<bool>,
}
