use serde::Deserialize;

use super::CollectionMediaDto;
use crate::dto::extension::{AcceptedTypeDto, ExtendsDto};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CollectionArrowDto {
    pub namespace: String,
    pub resolved: bool,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub media: Option<CollectionMediaDto>,
    #[serde(flatten)]
    pub extends: Option<ExtendsDto>,
    #[serde(default)]
    pub accepts: Option<Vec<AcceptedTypeDto>>,
    #[serde(default)]
    pub origin: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default)]
    pub host_confidence: Option<String>,
}
