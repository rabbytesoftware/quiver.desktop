use super::{Consent, MethodKind};
use crate::domain::ArrowState;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfferedMethod {
    pub name: String,
    pub kind: MethodKind,
    pub available_in: Vec<ArrowState>,
    pub consent: Consent,
}
