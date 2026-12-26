use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedType {
    pub key: String,
    pub label: String,
    pub plural: String,
}
