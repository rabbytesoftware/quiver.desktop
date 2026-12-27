use crate::domain::{ArrowEntry, Home, SearchEntry};
use crate::library::ListedArrow;
use crate::page_state::PageState;

const CATEGORY_TAKE: usize = 8;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct RecommendedModel {
    pub state: PageState,
    pub categories: Vec<String>,
    pub arrows: Vec<ListedArrow>,
}

pub fn build_recommended(
    home: Option<&Home>,
    has_failed: bool,
    library: &[ArrowEntry],
    category: Option<&str>,
) -> RecommendedModel {
    let all: Vec<SearchEntry> = home
        .into_iter()
        .flat_map(|home| &home.shelves)
        .flat_map(|shelf| shelf.arrows.iter().cloned())
        .collect();
    let categories = categories_of(&all);
    let state = state_of(home, has_failed, all.is_empty());
    let arrows: Vec<ListedArrow> = all
        .into_iter()
        .filter(|entry| category.is_none_or(|wanted| entry.tags.iter().any(|tag| tag == wanted)))
        .map(|entry| ListedArrow::of(entry, library))
        .collect();
    RecommendedModel {
        state,
        categories,
        arrows,
    }
}

fn state_of(
    home: Option<&Home>,
    has_failed: bool,
    is_empty: bool,
) -> PageState {
    match home {
        None => PageState::unread(has_failed),
        Some(home) if is_empty && home.refreshing => PageState::Loading,
        Some(_) if is_empty => PageState::Empty,
        Some(_) => PageState::Shown,
    }
}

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
                refreshed_at: Some("2026-12-25T00:00:00Z".into()),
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
    fn a_category_narrows_the_arrows_and_not_the_tags() {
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
                build_recommended(Some(&home), false, &[], category),
                RecommendedModel {
                    state: PageState::Shown,
                    categories: ["game", "chat", "database"].map(str::to_owned).to_vec(),
                    arrows: shown.into_iter().map(|i| new(&arrows[i])).collect(),
                },
                "{category:?}"
            );
        }
    }

    #[test]
    fn what_the_person_has_stays_with_its_row() {
        let library = [plain("github.com/x/a0@stable")];
        let mine = SearchEntry {
            installed: true,
            ..open(0, &[])
        };
        let other = open(1, &[]);
        let home = home(vec![mine.clone(), other.clone()]);
        assert_eq!(
            build_recommended(Some(&home), false, &library, None),
            RecommendedModel {
                state: PageState::Shown,
                categories: vec![],
                arrows: vec![
                    ListedArrow {
                        found: mine,
                        row: Some(library[0].clone()),
                    },
                    new(&other),
                ],
            }
        );
    }

    #[test]
    fn placeholders_show_only_while_quiver_core_fills_an_empty_snapshot() {
        let found = open(0, &[]);
        for (refreshing, was_filled, arrows, state) in [
            (true, true, vec![], PageState::Loading),
            (true, false, vec![], PageState::Loading),
            (false, true, vec![], PageState::Empty),
            (false, false, vec![], PageState::Empty),
            (true, true, vec![found.clone()], PageState::Shown),
            (true, false, vec![found.clone()], PageState::Shown),
            (false, true, vec![found.clone()], PageState::Shown),
            (false, false, vec![found], PageState::Shown),
        ] {
            let mut snapshot = Home {
                refreshing,
                ..home(arrows.clone())
            };
            if !was_filled {
                snapshot.shelves[0].refreshed_at = None;
            }
            let expected = RecommendedModel {
                state,
                categories: vec![],
                arrows: arrows.iter().map(new).collect(),
            };
            let model = build_recommended(Some(&snapshot), false, &[], None);
            assert_eq!(model, expected, "{refreshing} {was_filled}");
        }
    }

    #[test]
    fn a_page_without_an_answer_waits_or_says_that_it_failed() {
        let starting = Home {
            shelves: vec![],
            refreshing: true,
        };
        for (snapshot, has_failed, state) in [
            (Some(home(vec![open(0, &[])])), true, PageState::Shown),
            (Some(starting), false, PageState::Loading),
            (None, false, PageState::Loading),
            (None, true, PageState::Failed),
        ] {
            let model = build_recommended(snapshot.as_ref(), has_failed, &[], None);
            assert_eq!(model.state, state);
        }
    }
}
