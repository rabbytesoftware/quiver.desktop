use super::ExtensionRow;
use crate::domain::AcceptedType;

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionGroup {
    pub kind: AcceptedType,
    pub rows: Vec<ExtensionRow>,
}
