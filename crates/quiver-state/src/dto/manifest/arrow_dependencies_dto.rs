use serde::Deserialize;

use super::ArrowDependencyDto;

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowDependenciesDto {
    #[serde(default)]
    pub dependencies: Option<Vec<ArrowDependencyDto>>,
}
