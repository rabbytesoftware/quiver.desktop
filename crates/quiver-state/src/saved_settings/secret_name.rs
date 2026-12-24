use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SecretName {
    pub host: String,
    pub arrow: String,
    pub variable: String,
}

impl SecretName {
    pub fn new(
        host: &str,
        arrow: &str,
        variable: &str,
    ) -> Self {
        Self {
            host: host.into(),
            arrow: arrow.into(),
            variable: variable.into(),
        }
    }
}
