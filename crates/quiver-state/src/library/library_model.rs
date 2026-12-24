use super::LibraryFilter;
use crate::domain::{is_quiver_own_component, ArrowEntry};
use crate::page_state::PageState;
use crate::store::CatalogStatus;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct LibraryModel {
    pub counts: [(LibraryFilter, usize); 3],
    pub shown: Vec<ArrowEntry>,
    pub state: PageState,
}

impl LibraryModel {
    pub fn of(
        arrows: &[ArrowEntry],
        catalog: CatalogStatus,
        show_self_components: bool,
        filter: LibraryFilter,
    ) -> Self {
        let mut all: Vec<&ArrowEntry> = arrows
            .iter()
            .filter(|arrow| arrow.extends.is_none())
            .filter(|arrow| show_self_components || !is_quiver_own_component(&arrow.namespace))
            .collect();
        all.sort_by_key(|arrow| (arrow.name.to_lowercase(), arrow.name.clone()));
        let kept =
            |filter: LibraryFilter| all.iter().copied().filter(move |arrow| filter.keeps(arrow));
        Self {
            counts: LibraryFilter::ALL.map(|filter| (filter, kept(filter).count())),
            shown: kept(filter).cloned().collect(),
            state: match (arrows.is_empty(), catalog, all.is_empty()) {
                (true, CatalogStatus::Loading, _) => PageState::Loading,
                (true, CatalogStatus::Error, _) => PageState::Failed,
                (_, _, true) => PageState::Empty,
                (_, _, false) => PageState::Shown,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowState;
    use crate::library::fixtures::{entry, extension};

    fn arrow(
        namespace: &str,
        name: &str,
        state: ArrowState,
    ) -> ArrowEntry {
        ArrowEntry {
            state,
            ..entry(namespace, name)
        }
    }

    fn names(model: &LibraryModel) -> Vec<&str> {
        model
            .shown
            .iter()
            .map(|arrow| arrow.name.as_str())
            .collect()
    }

    #[test]
    fn a_chip_narrows_the_list_and_every_chip_keeps_its_count() {
        let library = [
            arrow("b", "bravo", ArrowState::Running),
            arrow("a", "Alpha", ArrowState::Ready),
            arrow("c", "Charlie", ArrowState::Outdated),
            extension("theme", "a", Some("a")),
        ];
        for (filter, shown) in [
            (LibraryFilter::All, vec!["Alpha", "bravo", "Charlie"]),
            (LibraryFilter::Running, vec!["bravo"]),
            (LibraryFilter::Updates, vec!["Charlie"]),
        ] {
            let model = LibraryModel::of(&library, CatalogStatus::Ready, true, filter);
            assert_eq!(names(&model), shown);
            assert_eq!(
                model.counts,
                [
                    (LibraryFilter::All, 3),
                    (LibraryFilter::Running, 1),
                    (LibraryFilter::Updates, 1),
                ]
            );
        }
    }

    #[test]
    fn quivers_own_components_hide_unless_shown() {
        let own = "github.com/rabbytesoftware/quiver.desktop@stable";
        let library = [arrow(own, "Desktop", ArrowState::Ready)];
        for show in [false, true] {
            let model = LibraryModel::of(&library, CatalogStatus::Ready, show, LibraryFilter::All);
            let state = match show {
                true => PageState::Shown,
                false => PageState::Empty,
            };
            assert_eq!(
                (names(&model).len(), model.state),
                (usize::from(show), state)
            );
        }
    }

    #[test]
    fn what_was_read_before_stays_while_the_library_is_read_again() {
        let kept = [arrow("a", "Alpha", ArrowState::Ready)];
        for (library, catalog, state) in [
            (&[][..], CatalogStatus::Loading, PageState::Loading),
            (&[][..], CatalogStatus::Error, PageState::Failed),
            (&[][..], CatalogStatus::Ready, PageState::Empty),
            (&kept[..], CatalogStatus::Loading, PageState::Shown),
            (&kept[..], CatalogStatus::Error, PageState::Shown),
        ] {
            let model = LibraryModel::of(library, catalog, true, LibraryFilter::All);
            assert_eq!(model.state, state, "{catalog:?}");
        }
    }
}
