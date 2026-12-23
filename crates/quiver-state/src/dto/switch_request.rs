use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SwitchRequestDto {
    pub selector: String,
    pub variables: BTreeMap<String, String>,
}
