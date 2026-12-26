use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AcceptedTypeDto {
    pub key: String,
    pub label: String,
    pub plural: String,
}
