use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub(super) enum FromPage {
    #[serde(rename = "hello")]
    Hello,
    #[serde(rename = "ws-open")]
    Open { id: String, path: String },
    #[serde(rename = "ws-send")]
    Send { id: String, data: String },
    #[serde(rename = "ws-close")]
    Close { id: String },
}
