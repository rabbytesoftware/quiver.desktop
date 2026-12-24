use super::PlatformCheck;
use crate::arrow_details::banner::Action;
use crate::domain::ConsentPermission;
use crate::queries::mutations::Variables;

#[derive(Debug, Clone, PartialEq)]
pub struct StartRequest {
    pub namespace: String,
    pub action: Action,
    pub variables: Variables,
    pub allowed: Vec<ConsentPermission>,
    pub platform_check: PlatformCheck,
}

impl StartRequest {
    pub fn new(
        namespace: &str,
        action: Action,
    ) -> Self {
        Self {
            namespace: namespace.into(),
            action,
            variables: Variables::new(),
            allowed: Vec::new(),
            platform_check: PlatformCheck::Ask,
        }
    }
}
