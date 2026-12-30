use serde::Deserialize;

use super::ArrowVersion;

#[derive(Deserialize)]
pub(super) struct ArrowItem {
    pub(super) namespace: String,
    #[serde(default)]
    pub(super) versions: Vec<ArrowVersion>,
}
