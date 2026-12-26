use serde::Deserialize;

use super::InstalledVersionDto;
use crate::dto::extension::{AcceptedTypeDto, ExtendsDto};
use crate::dto::search::MediaDto;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ArrowListResponseItemDto {
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub media: Option<MediaDto>,
    #[serde(default)]
    pub versions: Vec<InstalledVersionDto>,
    #[serde(default)]
    pub origin: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(flatten)]
    pub extends: Option<ExtendsDto>,
    #[serde(default)]
    pub accepts: Option<Vec<AcceptedTypeDto>>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub compatible_os: Option<Vec<String>>,
    #[serde(default)]
    pub stars: Option<u64>,
    #[serde(default)]
    pub startable: Option<bool>,
    #[serde(default)]
    pub host_confidence: Option<String>,
}
