use crate::domain::ArrowEntry;
use crate::extensions::version_shown;

pub fn row_named<'a>(
    rows: &'a [ArrowEntry],
    namespace: &'a str,
) -> Option<&'a ArrowEntry> {
    rows.iter()
        .find(|row| row.namespace == namespace)
        .or_else(|| version_shown(rows, namespace))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::{plain, used};

    #[test]
    fn a_version_finds_its_own_row_and_a_bare_name_the_one_that_is_shown() {
        let rows = [
            plain("app@never"),
            used("app@old", "2026-01-01T00:00:00Z"),
            used("app@recent", "2026-02-01T00:00:00Z"),
        ];
        for (namespace, expected) in [
            ("app@old", Some(&rows[1])),
            ("app@gone", None),
            ("app", Some(&rows[2])),
            ("missing", None),
        ] {
            assert_eq!(row_named(&rows, namespace), expected, "{namespace}");
        }
    }
}
