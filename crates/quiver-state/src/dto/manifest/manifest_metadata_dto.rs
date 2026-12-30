use serde::Deserialize;

use super::ArrowMediaDto;
use crate::domain::ArrowCredit;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ManifestMetadataDto {
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub maintainers: Option<Vec<ArrowCredit>>,
    #[serde(default)]
    pub credits: Option<Vec<ArrowCredit>>,
    #[serde(default)]
    pub media: Option<ArrowMediaDto>,
}
