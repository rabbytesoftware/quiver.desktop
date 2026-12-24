mod popular_shelf;

use crate::domain::Home;
use crate::library::{LibraryArrow, ListedArrow};
use crate::recommended::build_recommended;

pub use popular_shelf::PopularShelf;

const POPULAR_PREVIEW: usize = 6;

pub(super) fn popular_shelf(
    home: Option<&Home>,
    library: &[LibraryArrow],
    category: Option<&str>,
) -> PopularShelf {
    let popular = build_recommended(home, library, category);
    PopularShelf {
        hero: first_arrow(home, library),
        preview: popular.arrows.into_iter().take(POPULAR_PREVIEW).collect(),
        loaded: popular.loaded,
        categories: popular.categories,
    }
}

fn first_arrow(
    home: Option<&Home>,
    library: &[LibraryArrow],
) -> Option<ListedArrow> {
    let first = home?
        .shelves
        .iter()
        .find_map(|shelf| shelf.arrows.first())?;
    Some(ListedArrow::of(first.clone(), library.iter()))
}

/// True when the snapshot holds no arrow at all, held or not.
pub fn is_snapshot_empty(home: Option<&Home>) -> bool {
    home.is_none_or(|h| h.shelves.iter().all(|s| s.arrows.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{HomeShelf, SearchEntry};
    use crate::library::fixtures::plain;
    use crate::search::relevance::fixtures::entry;

    fn shelf(
        id: &str,
        arrows: Vec<SearchEntry>,
    ) -> HomeShelf {
        HomeShelf {
            id: id.into(),
            title: id.into(),
            refreshed_at: None,
            arrows,
        }
    }

    fn open(ns: &str) -> SearchEntry {
        SearchEntry {
            provenance: None,
            ..entry(ns, ns)
        }
    }

    #[test]
    fn the_snapshot_is_empty_only_when_no_shelf_holds_an_arrow() {
        assert!(is_snapshot_empty(None));
        assert!(is_snapshot_empty(Some(&Home {
            shelves: vec![shelf("a", vec![])],
            refreshing: false
        })));
        assert!(!is_snapshot_empty(Some(&Home {
            shelves: vec![shelf("a", vec![open("x")])],
            refreshing: false
        })));
    }

    #[test]
    fn popular_shows_six_of_a_category_and_the_first_arrow_stays_on_top() {
        let tagged = |number: usize| SearchEntry {
            tags: vec![["chat", "game"][number % 2].into()],
            ..open(&format!("n{number:02}"))
        };
        let library = [plain("n00@stable"), plain("n03@stable")];
        let home = Home {
            shelves: vec![
                shelf("empty", vec![]),
                shelf("popular", (0..16).map(tagged).collect()),
            ],
            refreshing: false,
        };
        let listed = |number: usize| ListedArrow::of(tagged(number), library.iter());
        for (category, preview, loaded) in [
            (None, [0, 1, 2, 3, 4, 5], 16),
            (Some("game"), [1, 3, 5, 7, 9, 11], 8),
        ] {
            assert_eq!(
                popular_shelf(Some(&home), &library, category),
                PopularShelf {
                    hero: Some(listed(0)),
                    preview: preview.map(listed).to_vec(),
                    loaded,
                    categories: vec!["chat".into(), "game".into()],
                }
            );
        }
    }
}
