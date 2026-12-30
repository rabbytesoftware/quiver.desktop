use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowReadmeDto {
    pub readme: String,
}
