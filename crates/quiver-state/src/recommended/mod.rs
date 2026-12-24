//! The Popular page that "View all" on Home's lead shelf leads to (port of `src/features/recommended`):
//! the shelf's arrows and category chips from their tags. Core's snapshot has no paging (a shelf's size is
//! its own config), so everything it holds is shown.

use crate::domain::{Home, SearchEntry};
use crate::library::{LibraryArrow, ListedArrow};

/// Category chips offered above the grid.
pub const CATEGORY_TAKE: usize = 8;

#[derive(Clone, PartialEq, Debug)]
pub struct RecommendedModel {
    pub total: usize,
    pub categories: Vec<String>,
    pub loaded: usize,
    pub arrows: Vec<ListedArrow>,
    pub show_skeleton: bool,
}

pub fn build_recommended(
    home: Option<&Home>,
    library: &[LibraryArrow],
    category: Option<&str>,
) -> RecommendedModel {
    let all: Vec<SearchEntry> = home
        .into_iter()
        .flat_map(|home| &home.shelves)
        .flat_map(|shelf| shelf.arrows.iter().cloned())
        .collect();
    let categories = categories_of(&all);
    let total = all.len();
    let arrows: Vec<ListedArrow> = all
        .into_iter()
        .filter(|entry| category.is_none_or(|wanted| entry.tags.iter().any(|tag| tag == wanted)))
        .map(|entry| ListedArrow::of(entry, library.iter()))
        .collect();
    RecommendedModel {
        total,
        categories,
        loaded: arrows.len(),
        arrows,
        show_skeleton: total == 0 && home.is_some_and(|home| home.refreshing),
    }
}

/// Every tag at least one arrow carries, in first-seen order (unlike result facets, a tag all arrows share is
/// still a category).
fn categories_of(all: &[SearchEntry]) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for tag in all.iter().flat_map(|a| a.tags.iter()) {
        if !tags.contains(tag) {
            tags.push(tag.clone());
        }
    }
    tags.truncate(CATEGORY_TAKE);
    tags
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::HomeShelf;
    use crate::library::fixtures::plain;
    use crate::search::relevance::fixtures::entry;

    fn open(
        i: usize,
        tags: &[&str],
    ) -> SearchEntry {
        SearchEntry {
            provenance: None,
            tags: tags.iter().map(|t| (*t).into()).collect(),
            ..entry(&format!("github.com/x/a{i}"), &format!("a{i}"))
        }
    }

    fn home(arrows: Vec<SearchEntry>) -> Home {
        Home {
            shelves: vec![HomeShelf {
                id: "p".into(),
                title: "Popular".into(),
                refreshed_at: None,
                arrows,
            }],
            refreshing: false,
        }
    }

    fn new(found: &SearchEntry) -> ListedArrow {
        ListedArrow {
            found: found.clone(),
            row: None,
        }
    }

    #[test]
    fn a_category_narrows_the_arrows_and_not_the_total() {
        let arrows = [
            open(0, &["game"]),
            open(1, &["chat", "game"]),
            open(2, &["database"]),
        ];
        let home = home(arrows.to_vec());
        for (category, shown) in [
            (None, vec![0, 1, 2]),
            (Some("game"), vec![0, 1]),
            (Some("music"), vec![]),
        ] {
            assert_eq!(
                build_recommended(Some(&home), &[], category),
                RecommendedModel {
                    total: 3,
                    categories: ["game", "chat", "database"].map(str::to_owned).to_vec(),
                    loaded: shown.len(),
                    arrows: shown.into_iter().map(|i| new(&arrows[i])).collect(),
                    show_skeleton: false,
                },
                "{category:?}"
            );
        }
    }

    #[test]
    fn what_the_person_has_stays_and_is_counted_with_its_row() {
        let library = [plain("github.com/x/a0@stable")];
        let mine = SearchEntry {
            installed: true,
            ..open(0, &[])
        };
        let other = open(1, &[]);
        let home = home(vec![mine.clone(), other.clone()]);
        assert_eq!(
            build_recommended(Some(&home), &library, None),
            RecommendedModel {
                total: 2,
                categories: vec![],
                loaded: 2,
                arrows: vec![
                    ListedArrow {
                        found: mine,
                        row: Some(library[0].entry.clone()),
                    },
                    new(&other),
                ],
                show_skeleton: false,
            }
        );
    }

    #[test]
    fn placeholders_show_only_while_an_empty_snapshot_fills() {
        for (snapshot, show_skeleton) in [
            (
                Some(Home {
                    shelves: vec![],
                    refreshing: true,
                }),
                true,
            ),
            (Some(home(vec![])), false),
            (None, false),
        ] {
            assert_eq!(
                build_recommended(snapshot.as_ref(), &[], None),
                RecommendedModel {
                    total: 0,
                    categories: vec![],
                    loaded: 0,
                    arrows: vec![],
                    show_skeleton,
                }
            );
        }
    }
}
