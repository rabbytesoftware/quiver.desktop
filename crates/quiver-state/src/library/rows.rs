use super::LibraryArrow;
use crate::namespace::bare_namespace;

pub fn row_of<'a>(
    namespace: &str,
    rows: impl DoubleEndedIterator<Item = &'a LibraryArrow> + Clone,
) -> Option<&'a LibraryArrow> {
    rows.clone()
        .find(|row| row.entry.namespace == namespace)
        .or_else(|| version_used_last(namespace, rows))
}

pub(super) fn version_used_last<'a>(
    bare: &str,
    rows: impl DoubleEndedIterator<Item = &'a LibraryArrow>,
) -> Option<&'a LibraryArrow> {
    rows.rev()
        .filter(|row| bare_namespace(&row.entry.namespace) == bare)
        .max_by_key(|row| row.entry.last_used_at.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::{plain, used};

    #[test]
    fn a_version_finds_its_own_row_and_a_bare_name_the_one_used_last() {
        let rows = [
            plain("app@never"),
            used("app@old", "2026-01-01T00:00:00Z"),
            used("app@recent", "2026-02-01T00:00:00Z"),
            plain("other@a"),
            plain("other@b"),
        ];
        for (namespace, expected) in [
            ("app@old", Some(&rows[1])),
            ("app@gone", None),
            ("app", Some(&rows[2])),
            ("other", Some(&rows[3])),
            ("missing", None),
        ] {
            assert_eq!(row_of(namespace, rows.iter()), expected, "{namespace}");
        }
    }
}
