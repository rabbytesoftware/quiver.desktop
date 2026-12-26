use serde::Deserialize;

use super::MediaDto;
use crate::dto::extension::{AcceptedTypeDto, ExtendsDto};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SearchResultDto {
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub media: Option<MediaDto>,
    #[serde(default)]
    pub versions: Option<Vec<String>>,
    #[serde(default)]
    pub compatible_os: Option<Vec<String>>,
    #[serde(default)]
    pub provenance: Option<String>,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub known: bool,
    #[serde(default)]
    pub stars: Option<u64>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub origin: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(flatten)]
    pub extends: Option<ExtendsDto>,
    #[serde(default)]
    pub accepts: Option<Vec<AcceptedTypeDto>>,
    #[serde(default)]
    pub host_confidence: Option<String>,
}
