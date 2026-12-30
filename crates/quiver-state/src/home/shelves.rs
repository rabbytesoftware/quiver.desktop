mod popular_shelf;

use super::HomeInput;
use crate::domain::Home;
use crate::library::{is_listed, ListedArrow};
use crate::recommended::{build_recommended, RecommendedInput};

pub use popular_shelf::PopularShelf;

const POPULAR_PREVIEW: usize = 6;

pub(super) fn popular_shelf(input: &HomeInput<'_>) -> PopularShelf {
    let popular = build_recommended(&RecommendedInput {
        home: input.home,
        has_failed: false,
        library: input.arrows,
        category: input.category,
        only_for: input.only_for,
    });
    PopularShelf {
        hero: first_arrow(input),
        preview: popular.arrows.into_iter().take(POPULAR_PREVIEW).collect(),
        categories: popular.categories,
    }
}

fn first_arrow(input: &HomeInput<'_>) -> Option<ListedArrow> {
    let mut on_shelves = input.home?.shelves.iter().flat_map(|shelf| &shelf.arrows);
    let first = on_shelves.find(|found| is_listed(found, input.arrows, input.only_for))?;
    Some(ListedArrow::of(first.clone(), input.arrows))
}

pub fn is_snapshot_empty(home: Option<&Home>) -> bool {
    home.is_none_or(|h| h.shelves.iter().all(|s| s.arrows.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowEntry, HomeShelf, SearchEntry};
    use crate::library::fixtures::plain;
    use crate::search::relevance::fixtures::entry;
    use crate::store::CatalogStatus;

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

    fn of<'a>(
        home: &'a Home,
        library: &'a [ArrowEntry],
    ) -> HomeInput<'a> {
        HomeInput {
            arrows: library,
            collections: &[],
            home: Some(home),
            category: None,
            catalog: CatalogStatus::Ready,
            is_connected: true,
            collections_loading: false,
            home_failed: false,
            show_self_components: true,
            only_for: None,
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
        let listed = |number: usize| ListedArrow::of(tagged(number), &library);
        for (category, preview) in [
            (None, [0, 1, 2, 3, 4, 5]),
            (Some("game"), [1, 3, 5, 7, 9, 11]),
        ] {
            assert_eq!(
                popular_shelf(&HomeInput {
                    category,
                    ..of(&home, &library)
                }),
                PopularShelf {
                    hero: Some(listed(0)),
                    preview: preview.map(listed).to_vec(),
                    categories: vec!["chat".into(), "game".into()],
                }
            );
        }
    }

    #[test]
    fn what_is_left_out_makes_room_for_what_was_fetched_beyond_the_shelf() {
        let made_for = |number: usize| SearchEntry {
            compatible_os: vec![["mac", "linux"][number % 2].into()],
            tags: vec![format!("tag-{number}")],
            ..open(&format!("n{number:02}"))
        };
        let home = Home {
            shelves: vec![shelf("popular", (0..16).map(made_for).collect())],
            refreshing: false,
        };
        let library = [plain("n04@stable")];
        let listed = |number: usize| ListedArrow::of(made_for(number), &library);
        for (only_for, hero, preview) in [
            (None, Some(0), vec![0, 1, 2, 3, 4, 5]),
            (Some("linux"), Some(1), vec![1, 3, 4, 5, 7, 9]),
            (Some("plan9"), Some(4), vec![4]),
        ] {
            let shown = popular_shelf(&HomeInput {
                only_for,
                ..of(&home, &library)
            });
            assert_eq!(shown.hero, hero.map(listed), "{only_for:?}");
            let preview: Vec<ListedArrow> = preview.into_iter().map(listed).collect();
            assert_eq!(shown.preview, preview, "{only_for:?}");
        }
        let nothing = popular_shelf(&HomeInput {
            only_for: Some("plan9"),
            ..of(&home, &[])
        });
        assert_eq!(nothing, PopularShelf::default());
    }
}
