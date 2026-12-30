use anyhow::Result;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::Serialize;
use serde_json::{json, Value};

pub fn text(s: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": s.into() }] })
}

pub fn pretty(value: &impl Serialize) -> Result<Value> {
    Ok(text(serde_json::to_string_pretty(value)?))
}

pub fn picture(png: &[u8]) -> Value {
    json!({ "content": [{ "type": "image", "mimeType": "image/png", "data": STANDARD.encode(png) }] })
}

pub fn error(s: impl Into<String>) -> Value {
    json!({ "isError": true, "content": [{ "type": "text", "text": s.into() }] })
}
