use crate::arrow_details::RunState;
use crate::domain::{ArrowEntry, SearchEntry, SearchProvenance};
use crate::library::LibraryArrow;
use crate::namespace::bare_namespace;
use crate::tile::{AcceptedType, Marks, MarksBook};

#[derive(Clone, Copy, Debug)]
pub struct AppPage<'a> {
    pub namespace: &'a str,
    pub accepts: &'a [AcceptedType],
    pub library: &'a [LibraryArrow],
}

impl AppPage<'_> {
    pub(super) fn installed(&self) -> Vec<SearchEntry> {
        self.extensions()
            .map(|arrow| &arrow.entry)
            .filter(|entry| {
                !matches!(
                    RunState::from(entry.state),
                    RunState::Absent | RunState::Removed
                )
            })
            .map(found_in_library)
            .collect()
    }

    pub(super) fn library_marks(&self) -> MarksBook {
        let mut marks = MarksBook::default();
        for arrow in self.extensions() {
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

    fn extensions(&self) -> impl Iterator<Item = &LibraryArrow> {
        let app = bare_namespace(self.namespace);
        self.library.iter().filter(move |arrow| {
            let extends = arrow.extends.as_ref();
            extends.is_some_and(|extends| bare_namespace(&extends.namespace) == app)
        })
    }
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
    use crate::library::fixtures::{entry, extension};

    #[test]
    fn only_what_extends_the_app_and_is_on_disk_is_installed() {
        let mut gone = extension("github.com/a/gone@stable", "github.com/x/app", None);
        gone.entry.state = ArrowState::Removed;
        let mine = extension("github.com/a/mine@stable", "github.com/x/app", None);
        let library = [
            mine.clone(),
            gone,
            extension("github.com/a/other@stable", "github.com/x/other", None),
            entry("github.com/x/app@stable", "App").into(),
        ];
        let page = AppPage {
            namespace: "github.com/x/app@stable",
            accepts: &[],
            library: &library,
        };
        assert_eq!(page.installed(), [found_in_library(&mine.entry)]);
        assert_eq!(
            page.library_marks()
                .of("github.com/a/mine")
                .map(|marks| marks.extends.clone()),
            Some(mine.extends)
        );
    }
}
