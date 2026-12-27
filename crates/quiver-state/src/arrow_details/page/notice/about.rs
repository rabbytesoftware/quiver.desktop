use crate::domain::{ArrowDetail, ArrowEntry};
use crate::extensions::parent_of;
use crate::library::rows::row_named;

pub(super) struct About<'a> {
    pub name: &'a str,
    pub namespace: &'a str,
    pub parent: Option<&'a str>,
    pub other_host: Option<&'a str>,
    entries: &'a [ArrowEntry],
}

impl<'a> About<'a> {
    pub fn page(
        detail: &'a ArrowDetail,
        entries: &'a [ArrowEntry],
        other_host: Option<&'a str>,
    ) -> Self {
        Self {
            other_host,
            name: &detail.name,
            namespace: &detail.namespace,
            parent: parent_of(detail.parent.as_deref(), detail.extends.as_ref()),
            entries,
        }
    }

    pub fn row(
        entry: &'a ArrowEntry,
        entries: &'a [ArrowEntry],
    ) -> Self {
        Self {
            other_host: None,
            name: &entry.name,
            namespace: &entry.namespace,
            parent: parent_of(entry.parent.as_deref(), entry.extends.as_ref()),
            entries,
        }
    }

    pub fn name_of(
        &self,
        namespace: &str,
    ) -> Option<String> {
        row_named(self.entries, namespace).map(|entry| entry.name.clone())
    }
}
