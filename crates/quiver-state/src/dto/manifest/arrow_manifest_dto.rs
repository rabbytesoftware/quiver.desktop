use indexmap::IndexMap;
use serde::Deserialize;

use super::{ManifestContentDto, TargetManifestDto};
use crate::domain::ArrowVariable;

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowManifestDto {
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub variables: Option<Vec<ArrowVariable>>,
    #[serde(default)]
    pub targets: Option<IndexMap<String, TargetManifestDto>>,
    #[serde(default)]
    pub manifest: Option<ManifestContentDto>,
}
