use serde::{Deserialize, Serialize};
use uuid::Uuid;

const ACCOUNT_MARK: char = '#';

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

    pub(in crate::saved_settings) fn in_account(
        &self,
        account: &str,
    ) -> Self {
        Self::new(&self.host, account, &self.variable)
    }

    pub(super) fn new_account(&self) -> Self {
        self.in_account(&format!("{}{ACCOUNT_MARK}{}", self.arrow, Uuid::new_v4()))
    }

    pub(super) fn is_named_in(
        &self,
        text: &str,
    ) -> bool {
        let own_part = self.arrow.rsplit(ACCOUNT_MARK).next();
        own_part.is_some_and(|own_part| text.contains(own_part))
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
