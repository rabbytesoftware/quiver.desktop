mod recommended_input;

use std::collections::HashSet;

use crate::domain::{Home, SearchEntry};
use crate::library::{is_listed, ListedArrow};
use crate::namespace::bare_namespace;
use crate::page_state::PageState;

pub use recommended_input::RecommendedInput;

const CATEGORY_TAKE: usize = 8;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct RecommendedModel {
    pub state: PageState,
    pub categories: Vec<String>,
    pub arrows: Vec<ListedArrow>,
}

pub fn build_recommended(input: &RecommendedInput<'_>) -> RecommendedModel {
    let mut all = input.home.map(each_arrow_once).unwrap_or_default();
    all.retain(|found| is_listed(found, input.library, input.only_for));
    let categories = categories_of(&all);
    let state = state_of(input.home, input.has_failed, all.is_empty());
    let arrows: Vec<ListedArrow> = all
        .into_iter()
        .filter(|entry| {
            let wanted = input.category;
            wanted.is_none_or(|wanted| entry.tags.iter().any(|tag| tag == wanted))
        })
        .map(|entry| ListedArrow::of(entry, input.library))
        .collect();
    RecommendedModel {
        state,
        categories,
        arrows,
    }
}

fn each_arrow_once(home: &Home) -> Vec<SearchEntry> {
    let mut seen = HashSet::new();
    let on_shelves = home.shelves.iter().flat_map(|shelf| &shelf.arrows);
    on_shelves
        .filter(|entry| seen.insert(bare_namespace(&entry.namespace).to_ascii_lowercase()))
        .cloned()
        .collect()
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
                build_recommended(&RecommendedInput {
                    home: Some(&home),
                    category,
                    ..RecommendedInput::default()
                }),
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
    fn an_arrow_on_two_shelves_is_shown_once_where_it_came_first() {
        let first = open(0, &["game"]);
        let again = SearchEntry {
            namespace: "github.com/X/a0@beta".into(),
            tags: vec!["music".into()],
            ..first.clone()
        };
        let (before, after) = (open(1, &["chat"]), open(2, &["game"]));
        let shelf = |arrows: &[&SearchEntry]| HomeShelf {
            arrows: arrows.iter().map(|entry| (*entry).clone()).collect(),
            ..home(vec![]).shelves.remove(0)
        };
        let home = Home {
            shelves: vec![shelf(&[&before, &first]), shelf(&[&again, &after])],
            refreshing: false,
        };
        for (category, shown) in [
            (None, vec![&before, &first, &after]),
            (Some("game"), vec![&first, &after]),
            (Some("music"), vec![]),
        ] {
            assert_eq!(
                build_recommended(&RecommendedInput {
                    home: Some(&home),
                    category,
                    ..RecommendedInput::default()
                }),
                RecommendedModel {
                    state: PageState::Shown,
                    categories: ["chat", "game"].map(str::to_owned).to_vec(),
                    arrows: shown.into_iter().map(new).collect(),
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
            build_recommended(&RecommendedInput {
                home: Some(&home),
                library: &library,
                ..RecommendedInput::default()
            }),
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
            let model = build_recommended(&RecommendedInput {
                home: Some(&snapshot),
                ..RecommendedInput::default()
            });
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
            let model = build_recommended(&RecommendedInput {
                home: snapshot.as_ref(),
                has_failed,
                ..RecommendedInput::default()
            });
            assert_eq!(model.state, state);
        }
    }

    #[test]
    fn nothing_that_fits_is_an_empty_page_and_its_tags_go_too() {
        let mac = SearchEntry {
            compatible_os: vec!["mac".into()],
            ..open(0, &["chat"])
        };
        let home = home(vec![mac.clone()]);
        let everything = RecommendedModel {
            state: PageState::Shown,
            categories: vec!["chat".into()],
            arrows: vec![new(&mac)],
        };
        let nothing = RecommendedModel {
            state: PageState::Empty,
            ..RecommendedModel::default()
        };
        for (only_for, wanted) in [
            (Some("mac"), &everything),
            (None, &everything),
            (Some("linux"), &nothing),
        ] {
            let model = build_recommended(&RecommendedInput {
                home: Some(&home),
                only_for,
                ..RecommendedInput::default()
            });
            assert_eq!(&model, wanted, "{only_for:?}");
        }
    }
}
