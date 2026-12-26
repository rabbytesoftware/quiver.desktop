use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct ConfigRow {
    pub key: String,
    pub value: Value,
}
