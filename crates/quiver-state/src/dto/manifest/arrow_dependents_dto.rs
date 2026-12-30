use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowDependentsDto {
    #[serde(default)]
    pub dependents: Option<Vec<String>>,
}
