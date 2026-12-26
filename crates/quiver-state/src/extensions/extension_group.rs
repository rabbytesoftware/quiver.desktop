use crate::domain::{AcceptedType, ArrowEntry};

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionGroup {
    pub kind: AcceptedType,
    pub rows: Vec<ArrowEntry>,
}
