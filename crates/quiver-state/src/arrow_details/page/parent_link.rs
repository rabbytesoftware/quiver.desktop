use crate::domain::{ArrowDetail, ArrowEntry};
use crate::extensions::version_shown;
use crate::namespace::name_in;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentLink {
    pub namespace: String,
    pub name: String,
}

impl ParentLink {
    pub fn of(
        detail: &ArrowDetail,
        entries: &[ArrowEntry],
    ) -> Option<Self> {
        let namespace = detail.extends.as_ref()?.namespace.clone();
        let name = version_shown(entries, &namespace).map_or_else(
            || name_in(&namespace).to_string(),
            |parent| parent.name.clone(),
        );
        Some(Self { namespace, name })
    }
}
