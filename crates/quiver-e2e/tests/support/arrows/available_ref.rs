use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AvailableRef {
    #[serde(rename = "ref")]
    pub name: String,
}
