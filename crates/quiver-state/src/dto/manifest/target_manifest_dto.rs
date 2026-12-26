use indexmap::IndexMap;
use serde::Deserialize;

use super::MethodDto;
use crate::domain::{ArrowLifecycle, ArrowRequirement, Exposes};

#[derive(Debug, Clone, Deserialize)]
pub struct TargetManifestDto {
    pub requirements: ArrowRequirement,
    pub lifecycle: ArrowLifecycle,
    #[serde(default)]
    pub methods: Option<IndexMap<String, MethodDto>>,
    #[serde(default)]
    pub expose: Option<Exposes>,
}
