use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct ArrowVersion {
    #[serde(rename = "ref")]
    pub(super) reference: String,
    pub(super) resolved_ref: Option<String>,
}
