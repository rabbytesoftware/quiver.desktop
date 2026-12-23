use serde::Deserialize;

use super::consent_permission::ConsentPermissionDto;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ConsentDto {
    pub required: bool,
    #[serde(default)]
    pub permissions: Option<Vec<ConsentPermissionDto>>,
}
