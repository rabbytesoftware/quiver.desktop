use crate::domain::{ArrowDetail, ArrowPort};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsentArrow {
    pub namespace: String,
    pub name: String,
    pub ports: Vec<ArrowPort>,
}

impl ConsentArrow {
    pub fn of(detail: &ArrowDetail) -> Self {
        Self {
            namespace: detail.namespace.clone(),
            name: detail.name.clone(),
            ports: detail.netbridge.clone(),
        }
    }
}
