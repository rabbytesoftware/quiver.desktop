mod answer;
mod empty_state;
mod results_input;
mod results_model;
mod shelves;
mod source_line;

use self::answer::{matched, whole_answer};
use self::shelves::Shelves;
use super::narrow::{apply_selection, is_narrowed};
use super::offered::{offered_facets, FacetColumn};
use super::sort::sort_entries;
use crate::domain::SearchEntry;
use crate::i18n::{en::search as text, Key};
use crate::store::SearchPhase;

pub use empty_state::EmptyState;
pub use results_input::ResultsInput;
pub use results_model::ResultsModel;
pub use source_line::SourceLine;

pub fn build_results(input: &ResultsInput<'_>) -> ResultsModel {
    let extensions = input.extensions();
    let matched = matched(input, &extensions);
    let answer = whole_answer(input, &matched);
    let narrowed = apply_selection(&answer, input.selection);
    let shown = sort_entries(&narrowed, input.sort);
    let count = shown.len();
    let Shelves { vault, network } = Shelves::of(input, shown, &extensions);
    ResultsModel {
        count,
        count_label: count_label(input),
        vault,
        vault_title: vault_title(input),
        network,
        is_asking: input.is_asking(),
        narrowed_to_nothing: count == 0 && !answer.is_empty(),
        pass_failed: input.pass_failed,
        sortable: is_settled(input),
        source_line: input.summary.map(SourceLine::of),
        empty: EmptyState::of(input, &matched, &answer),
        facets: facets(input, &answer),
        answer,
    }
}

fn count_label(input: &ResultsInput<'_>) -> Key {
    let is_whole_page = input.has_no_words() && !is_narrowed(input.selection);
    match input.app_page {
        Some(_) if is_whole_page => text::EXTENSIONS_COUNT,
        _ => text::RESULTS_COUNT,
    }
}

fn vault_title(input: &ResultsInput<'_>) -> Key {
    match input.app_page {
        Some(_) => text::SHELF_INSTALLED,
        None => text::SHELF_VAULT,
    }
}

fn is_settled(input: &ResultsInput<'_>) -> bool {
    let has_only_installed = input.app_page.is_some() && input.has_no_words();
    has_only_installed || matches!(input.phase, SearchPhase::Settled | SearchPhase::Local)
}

fn facets(
    input: &ResultsInput<'_>,
    answer: &[SearchEntry],
) -> FacetColumn {
    let accepts = input.app_page.map_or(&[][..], |page| page.accepts);
    let asked: Vec<&str> = input
        .summary
        .map(|summary| {
            let hosts = summary.providers.iter();
            hosts.map(|provider| provider.host.as_str()).collect()
        })
        .unwrap_or_default();
    offered_facets(answer, accepts, &asked, input.selection)
}

#[cfg(test)]
mod tests {
    use super::results_input::fixtures::{held, network, settled, summary};
    use super::*;
    use crate::domain::AcceptedType;
    use crate::library::fixtures::{extension, plain};
    use crate::library::ListedArrow;
    use crate::search::narrow::{Facet, Selection};
    use crate::search::AppPage;

    const APP: &str = "github.com/x/app@stable";

    fn nothing_found() -> ResultsModel {
        ResultsModel {
            count: 0,
            count_label: text::RESULTS_COUNT,
            vault: vec![],
            vault_title: text::SHELF_VAULT,
            network: vec![],
            is_asking: false,
            narrowed_to_nothing: false,
            pass_failed: false,
            sortable: true,
            source_line: None,
            empty: None,
            facets: FacetColumn::default(),
            answer: vec![],
        }
    }

    fn without_row(found: &SearchEntry) -> ListedArrow {
        ListedArrow {
            found: found.clone(),
            row: None,
        }
    }

    #[test]
    fn a_general_search_has_the_vault_then_the_network() {
        let mine = held("github.com/a/rust-one", "rust one");
        let new = network("github.com/c/rust-two", "rust two");
        let asked = summary(&[true, false]);
        let library = [plain("github.com/a/rust-one@stable")];
        let input = ResultsInput {
            library: &library,
            local: std::slice::from_ref(&mine),
            streamed: std::slice::from_ref(&new),
            summary: Some(&asked),
            ..settled("rust")
        };
        let answer = vec![mine.clone(), new.clone()];
        assert_eq!(
            build_results(&input),
            ResultsModel {
                count: 2,
                vault: vec![ListedArrow {
                    found: mine,
                    row: Some(library[0].clone()),
                }],
                network: vec![without_row(&new)],
                source_line: Some(SourceLine {
                    sources: 2,
                    unavailable: 1,
                }),
                facets: offered_facets(
                    &answer,
                    &[],
                    &["github.com", "github.com"],
                    &Selection::default()
                ),
                answer,
                ..nothing_found()
            }
        );
    }

    #[test]
    fn narrowing_to_nothing_is_not_an_empty_answer() {
        let new = network("github.com/x/rust", "rust");
        let selection = Selection {
            host: vec!["codeberg.org".into()],
            ..Selection::default()
        };
        let input = ResultsInput {
            streamed: std::slice::from_ref(&new),
            selection: &selection,
            ..settled("rust")
        };
        let answer = vec![new.clone()];
        assert_eq!(
            build_results(&input),
            ResultsModel {
                narrowed_to_nothing: true,
                facets: offered_facets(&answer, &[], &[], &selection),
                answer,
                ..nothing_found()
            }
        );
    }

    #[test]
    fn a_blank_search_asks_for_words() {
        assert_eq!(
            build_results(&settled("")),
            ResultsModel {
                empty: Some(EmptyState::Idle),
                ..nothing_found()
            }
        );
    }

    #[test]
    fn sorting_waits_for_the_answer_to_stop_moving() {
        for (phase, pass_failed, sortable, is_asking) in [
            (SearchPhase::Idle, false, false, true),
            (SearchPhase::Local, false, true, true),
            (SearchPhase::Discovering, false, false, true),
            (SearchPhase::Discovering, true, false, false),
            (SearchPhase::Settling, true, false, false),
        ] {
            let input = ResultsInput {
                phase,
                pass_failed,
                ..settled("rust")
            };
            assert_eq!(
                build_results(&input),
                ResultsModel {
                    sortable,
                    is_asking,
                    pass_failed,
                    ..nothing_found()
                },
                "{phase:?}"
            );
        }
    }

    #[test]
    fn an_apps_page_shows_what_is_installed_until_something_is_typed() {
        let library = [
            plain(APP),
            extension("github.com/a/lint@v1", "github.com/x/app", Some(APP)),
            extension("github.com/a/rust-tool@v1", "github.com/x/app", Some(APP)),
        ];
        let accepts = [AcceptedType {
            key: "theme".into(),
            label: "Theme".into(),
            plural: "Themes".into(),
        }];
        let page = AppPage {
            namespace: APP,
            accepts: &accepts,
        };
        let new = network("github.com/b/rust-new", "rust new");
        let streamed = [new.clone()];
        let installed = super::super::app_page::installed_in(&library[1..]);
        let listed = |number: usize| ListedArrow {
            found: installed[number].clone(),
            row: Some(library[number + 1].clone()),
        };
        let nothing_typed = ResultsInput {
            phase: SearchPhase::Idle,
            app_page: Some(&page),
            library: &library,
            ..settled("")
        };
        let typed = ResultsInput {
            app_page: Some(&page),
            library: &library,
            streamed: &streamed,
            ..settled("rust")
        };
        for (input, count_label, vault, network, answer, themes) in [
            (
                nothing_typed,
                text::EXTENSIONS_COUNT,
                vec![listed(0), listed(1)],
                vec![],
                installed.clone(),
                2,
            ),
            (
                typed,
                text::RESULTS_COUNT,
                vec![listed(1)],
                vec![without_row(&new)],
                vec![installed[1].clone(), new.clone()],
                1,
            ),
        ] {
            assert_eq!(
                build_results(&input),
                ResultsModel {
                    count: answer.len(),
                    count_label,
                    vault,
                    vault_title: text::SHELF_INSTALLED,
                    network,
                    facets: FacetColumn {
                        types: vec![Facet {
                            value: "theme".into(),
                            label: "Themes".into(),
                            count: themes,
                            is_chosen: false,
                        }],
                        hosts: vec![Facet {
                            value: "github.com".into(),
                            label: "github.com".into(),
                            count: answer.len(),
                            is_chosen: false,
                        }],
                        ..FacetColumn::default()
                    },
                    answer,
                    ..nothing_found()
                }
            );
        }
    }
}
