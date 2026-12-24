mod popular_shelf;

use crate::domain::{is_held, Home, HomeShelf, SearchEntry};
use crate::recommended::build_recommended;

pub use popular_shelf::PopularShelf;

const POPULAR_PREVIEW: usize = 6;

pub(super) fn popular_shelf(
    home: Option<&Home>,
    category: Option<&str>,
) -> PopularShelf {
    let popular = build_recommended(home, category);
    let preview: Vec<SearchEntry> = popular.arrows.into_iter().take(POPULAR_PREVIEW).collect();
    PopularShelf {
        hero: visible_shelves(home)
            .into_iter()
            .flat_map(|shelf| shelf.arrows)
            .next(),
        preview,
        loaded: popular.loaded,
        categories: popular.categories,
    }
}

/// The shelves with held arrows dropped, and any shelf left empty removed.
pub fn visible_shelves(home: Option<&Home>) -> Vec<HomeShelf> {
    home.map(|h| h.shelves.as_slice())
        .unwrap_or_default()
        .iter()
        .filter_map(|shelf| {
            let arrows: Vec<_> = shelf
                .arrows
                .iter()
                .filter(|a| !is_held(a))
                .cloned()
                .collect();
            (!arrows.is_empty()).then(|| HomeShelf {
                arrows,
                ..shelf.clone()
            })
        })
        .collect()
}

/// True when the snapshot holds no arrow at all, held or not.
pub fn is_snapshot_empty(home: Option<&Home>) -> bool {
    home.is_none_or(|h| h.shelves.iter().all(|s| s.arrows.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::relevance::fixtures::entry;

    fn shelf(
        id: &str,
        arrows: Vec<crate::domain::SearchEntry>,
    ) -> HomeShelf {
        HomeShelf {
            id: id.into(),
            title: id.into(),
            refreshed_at: None,
            arrows,
        }
    }

    fn open(ns: &str) -> crate::domain::SearchEntry {
        crate::domain::SearchEntry {
            provenance: None,
            ..entry(ns, ns)
        }
    }

    #[test]
    fn held_arrows_drop_and_a_shelf_left_empty_goes_with_them() {
        let held = crate::domain::SearchEntry {
            installed: true,
            ..entry("h", "h")
        };
        let home = Home {
            shelves: vec![
                shelf("a", vec![held.clone(), open("x")]),
                shelf("b", vec![held]),
            ],
            refreshing: false,
        };
        let shown = visible_shelves(Some(&home));
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].arrows.len(), 1);
        assert!(visible_shelves(None).is_empty());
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
    fn popular_shows_six_of_a_category_and_the_hero_stays() {
        let tagged = |number: usize| crate::domain::SearchEntry {
            tags: vec![["chat", "game"][number % 2].into()],
            ..open(&format!("n{number:02}"))
        };
        let home = Home {
            shelves: vec![shelf("popular", (0..16).map(tagged).collect())],
            refreshing: false,
        };
        let categories = vec!["chat".to_owned(), "game".to_owned()];
        let picked = |numbers: &[usize]| numbers.iter().map(|n| tagged(*n)).collect();
        for (category, preview, loaded) in [
            (None, picked(&[0, 1, 2, 3, 4, 5]), 16),
            (Some("game"), picked(&[1, 3, 5, 7, 9, 11]), 8),
        ] {
            assert_eq!(
                popular_shelf(Some(&home), category),
                PopularShelf {
                    hero: Some(tagged(0)),
                    preview,
                    loaded,
                    categories: categories.clone(),
                }
            );
        }
    }
}
