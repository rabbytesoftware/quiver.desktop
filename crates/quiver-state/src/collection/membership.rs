use crate::domain::{ArrowEntry, CollectionArrow};
use crate::extensions::has_installed_version;
use crate::namespace::bare_namespace;

pub fn is_member_installed(
    member: &CollectionArrow,
    library: &[ArrowEntry],
) -> bool {
    has_installed_version(library, bare_namespace(&member.namespace))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowState;
    use crate::library::fixtures::plain;

    #[test]
    fn a_member_is_installed_when_any_version_of_it_is() {
        let library = [
            plain("github.com/x/a@v1"),
            ArrowEntry {
                state: ArrowState::Installing,
                ..plain("github.com/x/b@v1")
            },
        ];
        for (namespace, expected) in [
            ("github.com/x/a", true),
            ("github.com/x/b", false),
            ("github.com/x/c", false),
        ] {
            let member = CollectionArrow {
                namespace: namespace.into(),
                version: Some("v2".into()),
                resolved: true,
                ..CollectionArrow::default()
            };
            assert_eq!(
                is_member_installed(&member, &library),
                expected,
                "{namespace}"
            );
        }
    }
}
