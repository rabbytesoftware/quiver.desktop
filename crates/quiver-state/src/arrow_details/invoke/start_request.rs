use super::PlatformCheck;
use crate::arrow_details::banner::Action;
use crate::domain::ConsentPermission;

#[derive(Debug, Clone, PartialEq)]
pub struct StartRequest {
    pub host: String,
    pub namespace: String,
    pub shown_on: String,
    pub name: Option<String>,
    pub action: Action,
    pub allowed: Vec<ConsentPermission>,
    pub platform_check: PlatformCheck,
}

impl StartRequest {
    pub fn new(
        host: &str,
        namespace: &str,
        action: Action,
    ) -> Self {
        Self {
            host: host.into(),
            namespace: namespace.into(),
            shown_on: namespace.into(),
            name: None,
            action,
            allowed: Vec::new(),
            platform_check: PlatformCheck::Ask,
        }
    }

    pub fn shown_on(
        self,
        arrow: &str,
    ) -> Self {
        Self {
            shown_on: arrow.into(),
            ..self
        }
    }

    pub fn named(
        self,
        name: &str,
    ) -> Self {
        Self {
            name: Some(name.to_owned()).filter(|name| !name.is_empty()),
            ..self
        }
    }

    pub fn on_any_platform(self) -> Self {
        Self {
            platform_check: PlatformCheck::Accepted,
            ..self
        }
    }
}
