use super::super::narrow::{apply_selection, Selection};
use super::ResultsInput;
use crate::arrow_details::platform::platform_name;
use crate::domain::SearchEntry;
use crate::i18n::{en::search, Params, Translator};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EmptyState {
    Unreachable,
    Idle,
    WithRefusal,
    OnlyUnfit { platform: String },
    EmptyEverywhere,
}

impl EmptyState {
    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::Unreachable => tr.t(search::RESULTS_UNREACHABLE),
            Self::Idle => tr.t(search::RESULTS_IDLE),
            Self::WithRefusal => tr.t(search::RESULTS_EMPTY_WITH_REFUSAL),
            Self::OnlyUnfit { platform } => {
                let named = Params::new().with("platform", platform_name(platform));
                tr.t_with(search::RESULTS_ONLY_UNFIT, &named)
            }
            Self::EmptyEverywhere => tr.t(search::RESULTS_EMPTY_EVERYWHERE),
        }
    }

    pub(super) fn of(
        input: &ResultsInput<'_>,
        matched: &[SearchEntry],
        answer: &[SearchEntry],
    ) -> Option<Self> {
        if !answer.is_empty() {
            return Self::of_a_choice(input, matched, answer);
        }
        if input.local_error {
            return Some(Self::Unreachable);
        }
        if input.has_no_words() {
            return Some(Self::Idle);
        }
        if input.is_asking() || input.pass_failed {
            return None;
        }
        if !input.is_answered_by_all() {
            return Some(Self::WithRefusal);
        }
        let unfit = Self::only_unfit(input, matched, &Selection::default());
        Some(unfit.unwrap_or(Self::EmptyEverywhere))
    }

    fn of_a_choice(
        input: &ResultsInput<'_>,
        matched: &[SearchEntry],
        answer: &[SearchEntry],
    ) -> Option<Self> {
        let is_empty = apply_selection(answer, input.selection).is_empty();
        if !is_empty || !input.is_answered_by_all() {
            return None;
        }
        Self::only_unfit(input, matched, input.selection)
    }

    fn only_unfit(
        input: &ResultsInput<'_>,
        matched: &[SearchEntry],
        selection: &Selection,
    ) -> Option<Self> {
        let platform = input.only_for?;
        let left_out = input.asked().left_out(matched).into_iter();
        let left_out: Vec<SearchEntry> = left_out.cloned().collect();
        let is_chosen = !apply_selection(&left_out, selection).is_empty();
        is_chosen.then(|| Self::OnlyUnfit {
            platform: platform.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::results_input::fixtures::{network, settled, summary};
    use super::*;
    use crate::search::build_results;
    use crate::store::SearchPhase;

    #[test]
    fn it_says_why_there_is_nothing_once_that_is_known() {
        let refused = summary(&[true, false]);
        let answered = summary(&[true, true]);
        let asked = settled("rust");
        let in_phase = |phase| ResultsInput { phase, ..asked };
        for (name, input, expected) in [
            (
                "core is away",
                ResultsInput {
                    local_error: true,
                    ..asked
                },
                Some(EmptyState::Unreachable),
            ),
            ("no words", settled(" "), Some(EmptyState::Idle)),
            ("idle", in_phase(SearchPhase::Idle), None),
            ("local", in_phase(SearchPhase::Local), None),
            ("discovering", in_phase(SearchPhase::Discovering), None),
            ("settled", asked, Some(EmptyState::EmptyEverywhere)),
            (
                "everyone answered",
                ResultsInput {
                    summary: Some(&answered),
                    ..asked
                },
                Some(EmptyState::EmptyEverywhere),
            ),
            (
                "one refused",
                ResultsInput {
                    summary: Some(&refused),
                    ..asked
                },
                Some(EmptyState::WithRefusal),
            ),
            (
                "the pass failed",
                ResultsInput {
                    summary: Some(&refused),
                    pass_failed: true,
                    ..asked
                },
                None,
            ),
        ] {
            assert_eq!(EmptyState::of(&input, &[], &[]), expected, "{name}");
        }
    }

    #[test]
    fn an_answer_with_something_in_it_is_not_empty() {
        let answer = [network("github.com/x/rust", "rust")];
        assert_eq!(EmptyState::of(&settled("rust"), &answer, &answer), None);
    }

    const MAC: &str = "darwin/arm64";

    fn made_for(
        platform: &str,
        namespace: &str,
    ) -> SearchEntry {
        SearchEntry {
            compatible_os: vec![platform.into()],
            ..network(namespace, "rust")
        }
    }

    fn only_unfit() -> Option<EmptyState> {
        Some(EmptyState::OnlyUnfit {
            platform: MAC.into(),
        })
    }

    #[test]
    fn what_was_left_out_for_its_platform_is_the_reason_once_every_host_has_answered() {
        let (refused, answered) = (summary(&[true, false]), summary(&[true, true]));
        let unfit = [made_for("linux/amd64", "github.com/x/rust")];
        let on_a_mac = ResultsInput {
            streamed: &unfit,
            only_for: Some(MAC),
            summary: Some(&answered),
            ..settled("rust")
        };
        for (name, input, expected) in [
            (
                "nothing found",
                ResultsInput {
                    streamed: &[],
                    ..on_a_mac
                },
                Some(EmptyState::EmptyEverywhere),
            ),
            ("only unfit found", on_a_mac, only_unfit()),
            (
                "unfit found and a host refused",
                ResultsInput {
                    summary: Some(&refused),
                    ..on_a_mac
                },
                Some(EmptyState::WithRefusal),
            ),
            (
                "unfit found while the pass runs",
                ResultsInput {
                    phase: SearchPhase::Discovering,
                    summary: None,
                    ..on_a_mac
                },
                None,
            ),
            (
                "unfit found and the pass failed",
                ResultsInput {
                    pass_failed: true,
                    ..on_a_mac
                },
                None,
            ),
            (
                "an unfit one that doesn't match",
                ResultsInput {
                    query: "other",
                    local: &unfit,
                    streamed: &[],
                    ..on_a_mac
                },
                Some(EmptyState::EmptyEverywhere),
            ),
        ] {
            let results = build_results(&input);
            let awaits = input.phase == SearchPhase::Discovering;
            assert_eq!(
                (results.empty, results.is_asking),
                (expected, awaits),
                "{name}"
            );
        }
    }

    #[test]
    fn a_choice_that_leaves_nothing_says_whether_the_platform_or_the_choice_did() {
        let refused = summary(&[true, false]);
        let found = [
            made_for(MAC, "github.com/x/rust"),
            made_for("linux/amd64", "gitlab.com/x/rust"),
        ];
        let choice = |host: &str| Selection {
            host: vec![host.into()],
            ..Selection::default()
        };
        for (host, summary, expected) in [
            ("github.com", None, None),
            ("gitlab.com", None, only_unfit()),
            ("gitlab.com", Some(&refused), None),
            ("codeberg.org", None, None),
        ] {
            let selection = choice(host);
            let input = ResultsInput {
                streamed: &found,
                only_for: Some(MAC),
                selection: &selection,
                summary,
                ..settled("rust")
            };
            let results = build_results(&input);
            let is_narrowed = host != "github.com";
            assert_eq!(
                (results.empty, results.narrowed_to_nothing),
                (expected, is_narrowed),
                "{host}"
            );
        }
    }

    #[test]
    fn the_platform_is_named_as_the_page_of_an_arrow_names_it() {
        let said = only_unfit().map(|empty| empty.text(&Translator::default()));
        let expected = "Nothing that matched is made for macOS · arm64.";
        assert_eq!(said.as_deref(), Some(expected));
    }
}
