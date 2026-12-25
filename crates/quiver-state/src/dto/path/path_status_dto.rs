use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct PathStatusDto {
    pub bin_dir: String,
    #[serde(default)]
    pub on_path: Option<bool>,
    #[serde(default)]
    pub configured: Option<bool>,
    #[serde(default)]
    pub files: Option<Vec<String>>,
}
