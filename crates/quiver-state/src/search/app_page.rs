use crate::arrow_details::RunState;
use crate::domain::{ArrowEntry, SearchEntry, SearchProvenance};
use crate::library::merging::extensions_under;
use crate::library::rows::row_of;
use crate::library::{LibraryArrow, ListedArrow};
use crate::namespace::bare_namespace;
use crate::tile::{AcceptedType, Marks, MarksBook};

#[derive(Clone, Copy, Debug)]
pub struct AppPage<'a> {
    pub namespace: &'a str,
    pub accepts: &'a [AcceptedType],
}

impl AppPage<'_> {
    pub(super) fn extensions<'a>(
        &self,
        library: &'a [LibraryArrow],
    ) -> Vec<&'a LibraryArrow> {
        row_of(self.namespace, library.iter())
            .map(|app| extensions_under(app, library))
            .unwrap_or_default()
    }
}

pub(super) fn installed_in(extensions: &[&LibraryArrow]) -> Vec<SearchEntry> {
    extensions
        .iter()
        .filter(|arrow| arrow.run_state().is_installed())
        .map(|arrow| found_in_library(&arrow.entry))
        .collect()
}

pub(super) fn list_on_app_page(
    found: SearchEntry,
    extensions: &[&LibraryArrow],
) -> ListedArrow {
    let mut listed = ListedArrow::of(found, extensions.iter().copied());
    let row = listed.row.as_ref();
    listed.found.installed = row.is_some_and(|row| RunState::from(row.state).is_installed());
    listed
}

pub(super) fn library_marks(extensions: &[&LibraryArrow]) -> MarksBook {
    let mut marks = MarksBook::default();
    for arrow in extensions {
        marks.record(
            &arrow.entry.namespace,
            Marks {
                extends: arrow.extends.clone(),
                ..Marks::default()
            },
        );
    }
    marks
}

fn found_in_library(entry: &ArrowEntry) -> SearchEntry {
    SearchEntry {
        namespace: bare_namespace(&entry.namespace).to_owned(),
        name: entry.name.clone(),
        description: entry.description.clone(),
        tags: entry.tags.clone(),
        icon: entry.icon.clone(),
        banner: entry.banner.clone(),
        versions: vec![entry.version.clone()],
        compatible_os: Vec::new(),
        provenance: Some(SearchProvenance::Installed),
        installed: true,
        known: true,
        stars: None,
        source: None,
        origin: entry.origin,
        confidence: entry.confidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowState;
    use crate::library::fixtures::{extension, plain, used};

    const APP: &str = "github.com/x/app";

    fn library() -> [LibraryArrow; 6] {
        let mut gone = extension(
            "github.com/a/gone@stable",
            APP,
            Some("github.com/x/app@stable"),
        );
        gone.entry.state = ArrowState::Removed;
        [
            used("github.com/x/app@stable", "2026-02-01T00:00:00Z"),
            plain("github.com/x/app@beta"),
            extension(
                "github.com/a/mine@stable",
                APP,
                Some("github.com/x/app@stable"),
            ),
            extension(
                "github.com/a/trial@beta",
                APP,
                Some("github.com/x/app@beta"),
            ),
            gone,
            extension("github.com/a/other@stable", "github.com/x/other", None),
        ]
    }

    #[test]
    fn each_version_of_an_app_has_its_own_extensions() {
        let library = library();
        for (namespace, expected) in [
            ("github.com/x/app@stable", vec![&library[2], &library[4]]),
            ("github.com/x/app@beta", vec![&library[3]]),
            ("github.com/x/app", vec![&library[2], &library[4]]),
            ("github.com/x/app@gone", vec![]),
        ] {
            let page = AppPage {
                namespace,
                accepts: &[],
            };
            assert_eq!(page.extensions(&library), expected, "{namespace}");
        }
    }

    #[test]
    fn what_was_removed_is_not_installed() {
        let library = library();
        assert_eq!(
            installed_in(&[&library[2], &library[4]]),
            [found_in_library(&library[2].entry)]
        );
    }

    #[test]
    fn what_another_version_has_is_not_installed_in_this_one() {
        let library = library();
        let here = [&library[2]];
        for (kept, row) in [(&library[2], Some(&library[2])), (&library[3], None)] {
            let found = found_in_library(&kept.entry);
            assert_eq!(
                list_on_app_page(found.clone(), &here),
                ListedArrow {
                    found: SearchEntry {
                        installed: row.is_some(),
                        ..found
                    },
                    row: row.map(|row| row.entry.clone()),
                }
            );
        }
    }

    #[test]
    fn the_library_says_what_type_its_extensions_are() {
        let library = library();
        let mut expected = MarksBook::default();
        expected.record(
            "github.com/a/mine",
            Marks {
                extends: library[2].extends.clone(),
                ..Marks::default()
            },
        );
        assert_eq!(library_marks(&[&library[2]]), expected);
    }
}
