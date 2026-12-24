use super::LibraryFilter;
use crate::domain::{is_quiver_own_component, ArrowEntry};

#[derive(Clone, PartialEq, Debug)]
pub struct LibraryModel {
    pub counts: [(LibraryFilter, usize); 3],
    pub shown: Vec<ArrowEntry>,
    pub is_empty: bool,
}

impl LibraryModel {
    pub fn of(
        arrows: &[ArrowEntry],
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
            is_empty: all.is_empty(),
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
            let model = LibraryModel::of(&library, true, filter);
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
            let model = LibraryModel::of(&library, show, LibraryFilter::All);
            assert_eq!(
                (names(&model).len(), model.is_empty),
                (usize::from(show), !show)
            );
        }
    }
}
