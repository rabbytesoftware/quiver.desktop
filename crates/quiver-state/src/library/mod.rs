//! The full Library view that "View all N arrows" on Home leads to (port of `src/features/library`),
//! with the new design's All / Running / Updates chips.

mod library_arrow;
mod listed_arrow;
pub mod merging;
pub mod placement;
pub mod rows;
pub mod tree;

#[cfg(test)]
pub(crate) use library_arrow::fixtures;
pub use library_arrow::LibraryArrow;
pub use listed_arrow::ListedArrow;

use crate::arrow_details::RunState;
use crate::domain::{is_quiver_own_component, ArrowEntry};
use crate::i18n::{en::design, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LibraryFilter {
    #[default]
    All,
    Running,
    Updates,
}

pub const FILTERS: [LibraryFilter; 3] = [
    LibraryFilter::All,
    LibraryFilter::Running,
    LibraryFilter::Updates,
];

impl LibraryFilter {
    pub fn label(self) -> Key {
        match self {
            Self::All => design::LIBRARY_FILTER_ALL,
            Self::Running => design::LIBRARY_FILTER_RUNNING,
            Self::Updates => design::LIBRARY_FILTER_UPDATES,
        }
    }

    fn keeps(
        self,
        arrow: &ArrowEntry,
        updates: &[String],
    ) -> bool {
        match self {
            Self::All => true,
            Self::Running => RunState::from(arrow.state) == RunState::Running,
            Self::Updates => updates.contains(&arrow.namespace),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct LibraryModel {
    /// "13 installed arrows" counts every arrow, whatever chip is on.
    pub total: usize,
    pub counts: [(LibraryFilter, usize); 3],
    pub shown: Vec<ArrowEntry>,
}

pub fn build_library(
    arrows: &[LibraryArrow],
    updates: &[String],
    show_self_components: bool,
    filter: LibraryFilter,
) -> LibraryModel {
    let mut all: Vec<&ArrowEntry> = arrows
        .iter()
        .filter(|arrow| !arrow.is_extension())
        .map(|arrow| &arrow.entry)
        .filter(|arrow| show_self_components || !is_quiver_own_component(&arrow.namespace))
        .collect();
    all.sort_by_key(|arrow| (arrow.name.to_lowercase(), arrow.name.clone()));
    let kept = |filter: LibraryFilter| {
        all.iter()
            .copied()
            .filter(move |arrow| filter.keeps(arrow, updates))
    };
    LibraryModel {
        total: all.len(),
        counts: FILTERS.map(|filter| (filter, kept(filter).count())),
        shown: kept(filter).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::library_arrow::fixtures::{entry, extension};
    use super::*;
    use crate::domain::ArrowState;

    fn arrow(
        ns: &str,
        name: &str,
        state: ArrowState,
    ) -> LibraryArrow {
        ArrowEntry {
            state,
            ..entry(ns, name)
        }
        .into()
    }

    fn library() -> Vec<LibraryArrow> {
        vec![
            arrow("b", "bravo", ArrowState::Running),
            arrow("a", "Alpha", ArrowState::Ready),
            arrow("c", "Charlie", ArrowState::Ready),
        ]
    }

    #[test]
    fn sorted_by_name_ignoring_case_with_counts_for_every_chip() {
        let model = build_library(&library(), &["c".into()], true, LibraryFilter::All);
        let names: Vec<_> = model.shown.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "bravo", "Charlie"]);
        assert_eq!(
            model.counts,
            [
                (LibraryFilter::All, 3),
                (LibraryFilter::Running, 1),
                (LibraryFilter::Updates, 1)
            ]
        );
    }

    #[test]
    fn a_chip_narrows_the_list_but_not_the_counts() {
        let running = build_library(&library(), &["c".into()], true, LibraryFilter::Running);
        assert_eq!(running.shown.len(), 1);
        assert_eq!(running.shown[0].name, "bravo");
        assert_eq!(running.total, 3);
        let updates = build_library(&library(), &["c".into()], true, LibraryFilter::Updates);
        assert_eq!(updates.shown[0].name, "Charlie");
    }

    #[test]
    fn extensions_are_left_to_the_pages_of_their_apps() {
        let arrows = [
            arrow("app", "App", ArrowState::Ready),
            extension("theme", "app", Some("app")),
        ];
        assert_eq!(
            build_library(&arrows, &[], true, LibraryFilter::All),
            LibraryModel {
                total: 1,
                counts: [
                    (LibraryFilter::All, 1),
                    (LibraryFilter::Running, 0),
                    (LibraryFilter::Updates, 0),
                ],
                shown: vec![entry("app", "App")],
            }
        );
    }

    #[test]
    fn quivers_own_components_hide_unless_shown() {
        let arrows = [arrow(
            "github.com/rabbytesoftware/quiver.desktop@stable",
            "Desktop",
            ArrowState::Ready,
        )];
        assert_eq!(
            build_library(&arrows, &[], false, LibraryFilter::All).total,
            0
        );
        assert_eq!(
            build_library(&arrows, &[], true, LibraryFilter::All).total,
            1
        );
    }
}
