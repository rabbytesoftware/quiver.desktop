use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

    pub(super) fn new_account(&self) -> Self {
        Self {
            arrow: format!("{}#{}", self.arrow, Uuid::new_v4()),
            ..self.clone()
        }
    }

    pub fn belongs_to(
        &self,
        host: &str,
        arrow: &str,
    ) -> bool {
        self.host == host && self.arrow == arrow
    }

    pub fn moved(
        self,
        host: &str,
        from: &str,
        to: &str,
    ) -> Self {
        match self.belongs_to(host, from) {
            true => Self {
                arrow: to.into(),
                ..self
            },
            false => self,
        }
    }
}
