use super::rows::row_of;
use super::LibraryArrow;
use crate::domain::{ArrowEntry, SearchEntry};

#[derive(Clone, Debug, PartialEq)]
pub struct ListedArrow {
    pub found: SearchEntry,
    pub row: Option<ArrowEntry>,
}

impl ListedArrow {
    pub fn of<'a>(
        found: SearchEntry,
        rows: impl DoubleEndedIterator<Item = &'a LibraryArrow> + Clone,
    ) -> Self {
        let row = row_of(&found.namespace, rows).map(|row| row.entry.clone());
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
            ("github.com/a/b", Some(library[0].entry.clone())),
            ("github.com/a/c", None),
        ] {
            let found = entry(namespace, "x");
            assert_eq!(
                ListedArrow::of(found.clone(), library.iter()),
                ListedArrow { found, row }
            );
        }
    }
}
