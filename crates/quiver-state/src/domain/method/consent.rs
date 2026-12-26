use super::ConsentPermission;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Consent {
    pub required: bool,
    pub permissions: Vec<ConsentPermission>,
}
