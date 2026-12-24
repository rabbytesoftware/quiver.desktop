use crate::arrow_details::banner::{has_started, UNINSTALL};
use crate::domain::{is_quiver_own_component, ArrowDetail, ArrowState, DownloadJob, Outcome};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    Uninstall,
    RemoveFromLibrary,
}

fn uninstall_went_wrong(detail: &ArrowDetail) -> bool {
    detail
        .last_return
        .as_ref()
        .is_some_and(|last| last.method_name() == UNINSTALL && last.outcome != Outcome::Success)
}

fn is_busy(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> bool {
    detail.active_run.is_some() || detail.side_run.is_some() || job.is_some_and(has_started)
}

pub fn offered_removals(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Vec<Removal> {
    if is_busy(detail, job) || is_quiver_own_component(&detail.namespace) {
        return Vec::new();
    }
    let can_leave = detail.user_installed && job.is_none();
    let leaves = can_leave.then_some(Removal::RemoveFromLibrary);
    match detail.state {
        ArrowState::Ready | ArrowState::Outdated => {
            let leaves = leaves.filter(|_| uninstall_went_wrong(detail));
            [Some(Removal::Uninstall), leaves]
                .into_iter()
                .flatten()
                .collect()
        }
        ArrowState::Absent | ArrowState::Removed => leaves.into_iter().collect(),
        ArrowState::Installing
        | ArrowState::Updating
        | ArrowState::Running
        | ArrowState::Stopping
        | ArrowState::Draining
        | ArrowState::Detached
        | ArrowState::Uninstalling => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveRun, DownloadStage, LastReturn};
    use ArrowState as S;

    const NONE: &[Removal] = &[];
    const LEAVE: &[Removal] = &[Removal::RemoveFromLibrary];
    const UNINSTALLED: &[Removal] = &[Removal::Uninstall];
    const BOTH: &[Removal] = &[Removal::Uninstall, Removal::RemoveFromLibrary];

    fn detail(state: ArrowState) -> ArrowDetail {
        ArrowDetail {
            namespace: "github.com/acme/game@stable".into(),
            user_installed: true,
            state,
            ..ArrowDetail::default()
        }
    }

    fn after(
        state: ArrowState,
        method: &str,
        outcome: Outcome,
    ) -> ArrowDetail {
        ArrowDetail {
            last_return: Some(LastReturn {
                method: method.into(),
                outcome,
                ..LastReturn::default()
            }),
            ..detail(state)
        }
    }

    #[test]
    fn every_state_offers_its_removals() {
        for (state, offered) in [
            (S::Absent, LEAVE),
            (S::Removed, LEAVE),
            (S::Ready, UNINSTALLED),
            (S::Outdated, UNINSTALLED),
            (S::Installing, NONE),
            (S::Updating, NONE),
            (S::Running, NONE),
            (S::Stopping, NONE),
            (S::Draining, NONE),
            (S::Detached, NONE),
            (S::Uninstalling, NONE),
        ] {
            assert_eq!(offered_removals(&detail(state), None), offered, "{state:?}");
        }
        let browsed = ArrowDetail {
            user_installed: false,
            ..detail(S::Absent)
        };
        assert_eq!(offered_removals(&browsed, None), NONE);
    }

    #[test]
    fn only_an_uninstall_that_went_wrong_lets_what_is_installed_leave_the_library() {
        for (method, outcome, offered) in [
            ("uninstall", Outcome::Failed, BOTH),
            ("uninstall", Outcome::Cancelled, BOTH),
            ("uninstall", Outcome::Unknown, BOTH),
            ("uninstall", Outcome::Success, UNINSTALLED),
            ("execute", Outcome::Failed, UNINSTALLED),
        ] {
            for state in [S::Ready, S::Outdated] {
                let shown = after(state, method, outcome);
                assert_eq!(
                    offered_removals(&shown, None),
                    offered,
                    "{method} {outcome:?}"
                );
            }
        }
    }

    #[test]
    fn what_is_not_installed_can_always_leave_the_library() {
        for state in [S::Absent, S::Removed] {
            for (method, outcome) in [
                ("install", Outcome::Failed),
                ("install", Outcome::Cancelled),
                ("uninstall", Outcome::Failed),
                ("uninstall", Outcome::Success),
            ] {
                let shown = ArrowDetail {
                    installed_at: Some("2026-12-17T10:00:00Z".into()),
                    ..after(state, method, outcome)
                };
                assert_eq!(
                    offered_removals(&shown, None),
                    LEAVE,
                    "{method} {outcome:?}"
                );
            }
        }
    }

    #[test]
    fn what_a_job_is_about_stays_in_the_library_and_is_uninstalled_only_before_its_steps() {
        for (state, offered) in [(S::Ready, UNINSTALLED), (S::Absent, NONE)] {
            for (stage, offered) in [
                (DownloadStage::Queued, offered),
                (DownloadStage::Downloading, offered),
                (DownloadStage::Installing, NONE),
            ] {
                let job = DownloadJob {
                    stage,
                    ..DownloadJob::default()
                };
                assert_eq!(offered_removals(&detail(state), Some(&job)), offered);
            }
        }
    }

    #[test]
    fn a_run_beside_it_and_quivers_own_arrows_offer_none() {
        let beside = ArrowDetail {
            side_run: Some(ActiveRun::default()),
            ..detail(S::Ready)
        };
        let own = ArrowDetail {
            namespace: "github.com/rabbytesoftware/quiver.core@stable".into(),
            ..detail(S::Ready)
        };
        for shown in [beside, own] {
            assert_eq!(offered_removals(&shown, None), NONE);
        }
    }
}
