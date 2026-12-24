use super::{badge_for, TileBadge, TileBadgeKind};
use crate::arrow_details::StatusGlyph;
use crate::domain::{ArrowState, DownloadVerb};
use crate::downloads::CardJob;
use crate::tile::TileInput;

pub(in crate::tile) fn badge_of(card: &TileInput) -> Option<TileBadge> {
    if let Some(label) = &card.custom_badge {
        return Some(still(TileBadgeKind::Custom(label.clone())));
    }
    let state = card.state?;
    let job = card.job.filter(|_| is_at_rest(card, state));
    match job {
        Some(job) if job.has_started() => Some(busy(steps_of(job))),
        _ if card.runs_a_method => Some(busy(TileBadgeKind::Working)),
        Some(job) => Some(still(TileBadgeKind::Job(job))),
        None => badge_for(state, card.user_installed, card.update_ahead, card.policy),
    }
}

fn steps_of(job: CardJob) -> TileBadgeKind {
    match job.verb {
        DownloadVerb::Install | DownloadVerb::Switch => TileBadgeKind::Installing,
        DownloadVerb::Update => TileBadgeKind::Updating,
    }
}

fn busy(kind: TileBadgeKind) -> TileBadge {
    TileBadge {
        kind,
        glyph: Some(StatusGlyph::Busy),
    }
}

fn still(kind: TileBadgeKind) -> TileBadge {
    TileBadge { kind, glyph: None }
}

fn is_at_rest(
    card: &TileInput,
    state: ArrowState,
) -> bool {
    !card.user_installed
        || matches!(
            state,
            ArrowState::Absent | ArrowState::Removed | ArrowState::Ready | ArrowState::Outdated
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloads::CardStage;

    fn card(
        state: ArrowState,
        job: Option<CardJob>,
    ) -> TileInput {
        TileInput {
            state: Some(state),
            user_installed: true,
            job,
            ..TileInput::arrow("github.com/a/b@stable", "B")
        }
    }

    #[test]
    fn an_arrow_at_rest_shows_its_job_and_the_steps_in_the_words_of_a_card() {
        use DownloadVerb::{Install, Switch, Update};
        for user_installed in [true, false] {
            for (stage, verb, steps) in [
                (CardStage::Waiting, Install, None),
                (CardStage::Downloading, Update, None),
                (
                    CardStage::Installing,
                    Install,
                    Some(TileBadgeKind::Installing),
                ),
                (
                    CardStage::Installing,
                    Switch,
                    Some(TileBadgeKind::Installing),
                ),
                (CardStage::Installing, Update, Some(TileBadgeKind::Updating)),
            ] {
                let job = CardJob { stage, verb };
                let expected = steps.map_or_else(|| still(TileBadgeKind::Job(job)), busy);
                for state in [ArrowState::Absent, ArrowState::Ready, ArrowState::Outdated] {
                    let card = TileInput {
                        user_installed,
                        ..card(state, Some(job))
                    };
                    assert_eq!(badge_of(&card), Some(expected.clone()), "{card:?}");
                }
            }
        }
    }

    #[test]
    fn an_arrow_that_is_up_keeps_its_own_badge_beside_a_job() {
        let job = CardJob {
            stage: CardStage::Waiting,
            verb: DownloadVerb::Update,
        };
        for state in [
            ArrowState::Running,
            ArrowState::Detached,
            ArrowState::Updating,
        ] {
            let alone = badge_of(&card(state, None));
            assert_eq!(badge_of(&card(state, Some(job))), alone, "{state:?}");
        }
    }

    #[test]
    fn a_method_that_runs_is_told_before_a_job_that_waits() {
        let job = |stage| CardJob {
            stage,
            verb: DownloadVerb::Update,
        };
        for (job, kind) in [
            (None, TileBadgeKind::Working),
            (Some(job(CardStage::Waiting)), TileBadgeKind::Working),
            (Some(job(CardStage::Installing)), TileBadgeKind::Updating),
        ] {
            let working = TileInput {
                runs_a_method: true,
                ..card(ArrowState::Ready, job)
            };
            assert_eq!(badge_of(&working), Some(busy(kind)), "{job:?}");
        }
    }
}
