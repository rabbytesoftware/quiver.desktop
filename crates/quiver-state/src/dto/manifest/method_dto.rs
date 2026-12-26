use serde::Deserialize;

use super::StepDto;
use crate::domain::ArrowState;

#[derive(Debug, Clone, Deserialize)]
pub struct MethodDto {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub available_in: Vec<ArrowState>,
    #[serde(default)]
    pub steps: Vec<StepDto>,
}
