use crate::arrow_details::RunState;
use crate::domain::{AcceptedType, ArrowEntry, SearchEntry, SearchProvenance};
use crate::extensions::extensions_of;
use crate::library::rows::row_named;
use crate::library::ListedArrow;
use crate::namespace::bare_namespace;

#[derive(Clone, Copy, Debug)]
pub struct AppPage<'a> {
    pub namespace: &'a str,
    pub accepts: &'a [AcceptedType],
}

impl AppPage<'_> {
    pub(super) fn extensions(
        &self,
        library: &[ArrowEntry],
    ) -> Vec<ArrowEntry> {
        row_named(library, self.namespace)
            .map(|app| extensions_of(library, &app.namespace))
            .unwrap_or_default()
    }
}

pub(super) fn installed_in(extensions: &[ArrowEntry]) -> Vec<SearchEntry> {
    extensions
        .iter()
        .filter(|row| RunState::from(row.state).is_installed())
        .map(found_in_library)
        .collect()
}

pub(super) fn list_on_app_page(
    found: SearchEntry,
    extensions: &[ArrowEntry],
) -> ListedArrow {
    let mut listed = ListedArrow::of(found, extensions);
    let row = listed.row.as_ref();
    listed.found.installed = row.is_some_and(|row| RunState::from(row.state).is_installed());
    listed
}

fn found_in_library(row: &ArrowEntry) -> SearchEntry {
    SearchEntry {
        namespace: bare_namespace(&row.namespace).to_owned(),
        name: row.name.clone(),
        description: row.description.clone(),
        tags: row.tags.clone(),
        icon: row.icon.clone(),
        banner: row.banner.clone(),
        versions: vec![row.version.clone()],
        compatible_os: row.compatible_os.clone(),
        provenance: Some(SearchProvenance::Installed),
        installed: true,
        known: true,
        stars: row.stars,
        source: None,
        origin: row.origin,
        confidence: row.confidence,
        host_confidence: row.host_confidence,
        extends: row.extends.clone(),
        accepts: row.accepts.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowState;
    use crate::library::fixtures::{extension, plain, used};

    const APP: &str = "github.com/x/app";

    fn library() -> [ArrowEntry; 6] {
        let mut gone = extension(
            "github.com/a/gone@stable",
            APP,
            Some("github.com/x/app@stable"),
        );
        gone.state = ArrowState::Removed;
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
            (
                "github.com/x/app@stable",
                vec![library[4].clone(), library[2].clone()],
            ),
            ("github.com/x/app@beta", vec![library[3].clone()]),
            (
                "github.com/x/app",
                vec![library[4].clone(), library[2].clone()],
            ),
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
            installed_in(&[library[2].clone(), library[4].clone()]),
            [found_in_library(&library[2])]
        );
    }

    #[test]
    fn what_another_version_has_is_not_installed_in_this_one() {
        let library = library();
        let here = [library[2].clone()];
        for (kept, row) in [(&library[2], Some(&library[2])), (&library[3], None)] {
            let found = found_in_library(kept);
            assert_eq!(
                list_on_app_page(found.clone(), &here),
                ListedArrow {
                    found: SearchEntry {
                        installed: row.is_some(),
                        ..found
                    },
                    row: row.cloned(),
                }
            );
        }
    }
}
