use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ArrowMediaDto {
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub banner: Option<String>,
}
