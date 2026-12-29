use crate::transport::http_status::{NOT_FOUND, SERVICE_UNAVAILABLE};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct ApiError {
    pub status: u16,
    pub message: String,
    pub code: Option<String>,
    pub detail: Option<Box<Value>>,
    pub namespace: Option<String>,
    pub is_unanswered: bool,
}

impl ApiError {
    pub fn new(
        message: impl Into<String>,
        status: u16,
    ) -> Self {
        Self {
            message: message.into(),
            status,
            code: None,
            detail: None,
            namespace: None,
            is_unanswered: false,
        }
    }

    pub fn unanswered(
        message: impl Into<String>,
        status: u16,
    ) -> Self {
        Self {
            is_unanswered: true,
            ..Self::new(message, status)
        }
    }

    pub fn transport(message: impl Into<String>) -> Self {
        Self::unanswered(message, 0)
    }

    pub fn without_what_core_said(&self) -> String {
        match self.is_unanswered {
            true => self.message.clone(),
            false => quiver_core_client::answered(self.status),
        }
    }

    pub fn affected_arrow(&self) -> Option<&str> {
        let detail = self.detail.as_ref()?;
        detail["namespaces"].get(0)?.as_str()
    }

    pub fn is_not_found(&self) -> bool {
        self.status == NOT_FOUND
    }
    pub fn is_not_ready(&self) -> bool {
        self.status == SERVICE_UNAVAILABLE
    }
}
