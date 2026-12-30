use crate::domain::{ArrowDetail, ArrowEntry, DependencyType};
use crate::extensions::dependents_beside_extensions;
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::Key;
use crate::namespace::{bare_namespace, name_in};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyLine {
    pub namespace: String,
    pub name: String,
    pub icon: Option<String>,
    pub kind: Option<Key>,
}

fn kind_label(kind: DependencyType) -> Key {
    match kind {
        DependencyType::Tool => keys::TOOL,
        DependencyType::Service => keys::SERVICE,
    }
}

impl DependencyLine {
    fn new(
        namespace: &str,
        kind: Option<Key>,
        entries: &[ArrowEntry],
    ) -> Self {
        let bare = bare_namespace(namespace);
        let known = entries
            .iter()
            .find(|entry| entry.namespace == namespace)
            .or_else(|| {
                entries
                    .iter()
                    .find(|entry| bare_namespace(&entry.namespace) == bare)
            });
        Self {
            namespace: namespace.into(),
            name: known.map_or_else(|| name_in(bare).into(), |entry| entry.name.clone()),
            icon: known.and_then(|entry| entry.icon.clone()),
            kind,
        }
    }

    pub fn used_by(
        detail: &ArrowDetail,
        entries: &[ArrowEntry],
    ) -> Vec<Self> {
        dependents_beside_extensions(detail, entries)
            .into_iter()
            .map(|namespace| Self::new(namespace, None, entries))
            .collect()
    }

    pub fn depends_on(
        detail: &ArrowDetail,
        entries: &[ArrowEntry],
    ) -> Vec<Self> {
        detail
            .dependencies
            .iter()
            .map(|needed| {
                Self::new(
                    &needed.namespace,
                    Some(kind_label(needed.dep_type)),
                    entries,
                )
            })
            .collect()
    }
}
