use crate::domain::{ArrowEntry, ArrowState, Extends};

pub(crate) fn entry(
    namespace: &str,
    name: &str,
) -> ArrowEntry {
    ArrowEntry {
        namespace: namespace.into(),
        name: name.into(),
        version: "v1".into(),
        state: ArrowState::Ready,
        ..ArrowEntry::default()
    }
}

pub(crate) fn plain(namespace: &str) -> ArrowEntry {
    entry(namespace, namespace)
}

pub(crate) fn used(
    namespace: &str,
    last_used_at: &str,
) -> ArrowEntry {
    ArrowEntry {
        last_used_at: Some(last_used_at.into()),
        ..plain(namespace)
    }
}

pub(crate) fn extension(
    namespace: &str,
    extends: &str,
    parent: Option<&str>,
) -> ArrowEntry {
    ArrowEntry {
        extends: Some(Extends {
            namespace: extends.into(),
            extension_type: "theme".into(),
        }),
        parent: parent.map(Into::into),
        ..plain(namespace)
    }
}
