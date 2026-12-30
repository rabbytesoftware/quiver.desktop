use serde::Deserialize;

use super::ManifestMetadataDto;
use crate::domain::{ArrowPort, ArrowVariable};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ManifestContentDto {
    #[serde(default)]
    pub metadata: Option<ManifestMetadataDto>,
    #[serde(default)]
    pub variables: Option<Vec<ArrowVariable>>,
    #[serde(default)]
    pub netbridge: Option<Vec<ArrowPort>>,
    #[serde(default)]
    pub readme: Option<String>,
}
