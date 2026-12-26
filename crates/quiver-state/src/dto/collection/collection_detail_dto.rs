use serde::Deserialize;

use super::{CollectionArrowDto, CollectionMediaDto};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CollectionDetailDto {
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub maintainers: Option<Vec<String>>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub media: Option<CollectionMediaDto>,
    #[serde(default)]
    pub arrows: Vec<CollectionArrowDto>,
    #[serde(default)]
    pub followed: bool,
}
