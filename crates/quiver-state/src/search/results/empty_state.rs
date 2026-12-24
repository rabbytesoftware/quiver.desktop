use super::{ResultsInput, SourceLine};
use crate::domain::SearchEntry;
use crate::i18n::{en::search, Key};
use crate::store::SearchPhase;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EmptyState {
    Unreachable,
    Idle,
    WithRefusal,
    EmptyEverywhere,
}

impl EmptyState {
    pub fn text(&self) -> Key {
        match self {
            Self::Unreachable => search::RESULTS_UNREACHABLE,
            Self::Idle => search::RESULTS_IDLE,
            Self::WithRefusal => search::RESULTS_EMPTY_WITH_REFUSAL,
            Self::EmptyEverywhere => search::RESULTS_EMPTY_EVERYWHERE,
        }
    }

    pub(super) fn of(
        input: &ResultsInput<'_>,
        answer: &[SearchEntry],
    ) -> Option<Self> {
        if !answer.is_empty() {
            return None;
        }
        if input.local_error {
            return Some(Self::Unreachable);
        }
        if input.has_no_words() {
            return Some(Self::Idle);
        }
        let is_still_asking = matches!(
            input.phase,
            SearchPhase::Idle | SearchPhase::Local | SearchPhase::Discovering
        );
        if is_still_asking || input.pass_failed {
            return None;
        }
        let refusals = input
            .summary
            .map_or(0, |summary| SourceLine::of(summary).unavailable);
        match refusals {
            0 => Some(Self::EmptyEverywhere),
            _ => Some(Self::WithRefusal),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::results_input::fixtures::{network, settled, summary};
    use super::*;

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
            assert_eq!(EmptyState::of(&input, &[]), expected, "{name}");
        }
    }

    #[test]
    fn an_answer_with_something_in_it_is_not_empty() {
        let answer = [network("github.com/x/rust", "rust")];
        assert_eq!(EmptyState::of(&settled("rust"), &answer), None);
    }
}
