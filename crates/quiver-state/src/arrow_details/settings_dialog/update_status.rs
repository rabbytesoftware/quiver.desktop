use crate::arrow_details::banner::Situation;
use crate::domain::{ArrowDetail, DownloadJob};
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateStatus {
    pub label: Key,
    pub can_update: bool,
}

fn is_accepted_now(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> bool {
    let is_free = job.is_none() && detail.side_run.is_none();
    let situation = Situation::of(detail, job);
    is_free && matches!(situation, Situation::UpdateAvailable | Situation::Running)
}

impl UpdateStatus {
    pub fn of(
        detail: &ArrowDetail,
        job: Option<&DownloadJob>,
    ) -> Self {
        let has_update = detail.has_update();
        Self {
            label: match has_update {
                true => keys::UPDATE_AVAILABLE,
                false => keys::UP_TO_DATE,
            },
            can_update: has_update && is_accepted_now(detail, job),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{game, job, run, with_update, GAME};
    use crate::domain::{ArrowState as S, DownloadStage, DownloadVerb};

    #[test]
    fn an_update_is_offered_in_every_state_core_accepts_it_in() {
        for (state, can_update) in [
            (S::Absent, false),
            (S::Installing, false),
            (S::Updating, false),
            (S::Ready, true),
            (S::Running, true),
            (S::Stopping, false),
            (S::Draining, false),
            (S::Detached, false),
            (S::Uninstalling, false),
            (S::Removed, false),
            (S::Outdated, true),
        ] {
            let newer = UpdateStatus {
                label: keys::UPDATE_AVAILABLE,
                can_update,
            };
            assert_eq!(
                UpdateStatus::of(&with_update(state), None),
                newer,
                "{state:?}"
            );
            if state == S::Outdated {
                continue;
            }
            let current = UpdateStatus {
                label: keys::UP_TO_DATE,
                can_update: false,
            };
            assert_eq!(UpdateStatus::of(&game(state), None), current, "{state:?}");
        }
    }

    #[test]
    fn an_update_is_offered_beside_a_run_but_not_beside_a_method() {
        for state in [S::Ready, S::Running, S::Outdated] {
            for (active, side, can_update) in [
                (Some("_execute"), None, state == S::Running),
                (Some("wipe"), None, false),
                (Some("_execute"), Some("backup"), false),
                (None, Some("backup"), false),
            ] {
                let detail = ArrowDetail {
                    active_run: active.map(run),
                    side_run: side.map(run),
                    ..with_update(state)
                };
                let status = UpdateStatus::of(&detail, None);
                assert_eq!(
                    status.can_update, can_update,
                    "{state:?} {active:?} {side:?}"
                );
            }
        }
    }

    #[test]
    fn an_update_is_not_offered_while_a_job_of_the_arrow_waits_or_runs() {
        use DownloadStage::{Cancelled, Done, Downloading, Failed, Installing, Queued};
        for (stage, can_update) in [
            (Queued, false),
            (Downloading, false),
            (Installing, false),
            (Done, true),
            (Failed, true),
            (Cancelled, true),
        ] {
            for verb in [DownloadVerb::Update, DownloadVerb::Switch] {
                for state in [S::Ready, S::Running, S::Outdated] {
                    let downloads = job(verb, stage, None);
                    let status = UpdateStatus::of(&with_update(state), downloads.active_job(GAME));
                    assert_eq!(
                        status.can_update, can_update,
                        "{stage:?} {verb:?} {state:?}"
                    );
                }
            }
        }
    }
}
