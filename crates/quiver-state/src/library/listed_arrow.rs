use super::rows::row_named;
use crate::domain::{ArrowEntry, SearchEntry};

#[derive(Clone, Debug, PartialEq)]
pub struct ListedArrow {
    pub found: SearchEntry,
    pub row: Option<ArrowEntry>,
}

impl ListedArrow {
    pub fn of(
        found: SearchEntry,
        rows: &[ArrowEntry],
    ) -> Self {
        let row = row_named(rows, &found.namespace).cloned();
        Self { found, row }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::used;
    use crate::search::relevance::fixtures::entry;

    #[test]
    fn an_arrow_of_the_library_brings_its_row() {
        let library = [used("github.com/a/b@stable", "2026-01-01T00:00:00Z")];
        for (namespace, row) in [
            ("github.com/a/b", Some(library[0].clone())),
            ("github.com/a/c", None),
        ] {
            let found = entry(namespace, "x");
            assert_eq!(
                ListedArrow::of(found.clone(), &library),
                ListedArrow { found, row }
            );
        }
    }
}
