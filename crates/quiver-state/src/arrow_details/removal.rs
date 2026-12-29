use crate::arrow_details::banner::UNINSTALL;
use crate::arrow_details::live::with_live;
use crate::domain::{
    is_quiver_own_component, ArrowDetail, ArrowEntry, ArrowState, DownloadJob, Outcome,
};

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
    let has_run = detail.active_run.is_some() || detail.beside_run.is_some();
    (has_run && !detail.is_only_open()) || job.is_some_and(|job| job.stage.has_started())
}

pub fn offered_removals(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Vec<Removal> {
    if detail.awaits_state {
        return Vec::new();
    }
    if is_busy(detail, job) || is_quiver_own_component(&detail.namespace) {
        return Vec::new();
    }
    let can_leave = detail.user_installed && job.is_none();
    let leaves = can_leave.then_some(Removal::RemoveFromLibrary);
    let state = match detail.is_only_open() {
        true => ArrowState::Ready,
        false => detail.state,
    };
    match state {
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

pub fn removal_to_ask(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Option<Removal> {
    offered_removals(detail, job).into_iter().next()
}

pub fn is_still_offered(
    removal: Removal,
    asked_about: &ArrowDetail,
    row: Option<&ArrowEntry>,
    job: Option<&DownloadJob>,
) -> bool {
    row.is_some_and(|row| {
        let now = with_live(asked_about.clone(), Some(row));
        offered_removals(&now, job).contains(&removal)
    })
}

pub fn can_still_go(
    removal: Removal,
    row_when_asked: Option<&ArrowEntry>,
    row: Option<&ArrowEntry>,
) -> bool {
    let Some(row) = row else {
        return row_when_asked.is_none();
    };
    match removal {
        Removal::Uninstall if row.awaits_state => true,
        Removal::Uninstall => row.state.is_installed() && row.state != ArrowState::Uninstalling,
        Removal::RemoveFromLibrary => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::opened_by_hand;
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
    fn nothing_is_offered_before_the_state_is_known() {
        let unread = ArrowDetail {
            awaits_state: true,
            ..detail(S::Absent)
        };
        assert_eq!(offered_removals(&unread, None), NONE);
    }

    #[test]
    fn the_uninstall_is_asked_before_the_library() {
        let failed = after(S::Ready, "uninstall", Outcome::Failed);
        for (shown, expected) in [
            (failed, Some(Removal::Uninstall)),
            (detail(S::Ready), Some(Removal::Uninstall)),
            (detail(S::Absent), Some(Removal::RemoveFromLibrary)),
            (detail(S::Running), None),
        ] {
            assert_eq!(removal_to_ask(&shown, None), expected, "{:?}", shown.state);
        }
    }

    #[test]
    fn an_answer_counts_only_while_the_removal_is_offered() {
        let row = |state| ArrowEntry {
            namespace: "github.com/acme/game@stable".into(),
            state,
            ..ArrowEntry::default()
        };
        for (now, expected) in [
            (Some(row(S::Ready)), true),
            (Some(row(S::Running)), false),
            (Some(row(S::Absent)), false),
            (None, false),
        ] {
            let still = is_still_offered(Removal::Uninstall, &detail(S::Ready), now.as_ref(), None);
            assert_eq!(still, expected, "{now:?}");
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
                (DownloadStage::Waiting, offered),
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
            beside_run: Some(ActiveRun::default()),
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

    #[test]
    fn an_app_opened_by_hand_is_uninstalled_as_at_rest() {
        let opened = |detail| ArrowDetail {
            active_run: Some(opened_by_hand()),
            ..detail
        };
        let beside = ArrowDetail {
            beside_run: Some(ActiveRun::default()),
            ..opened(detail(S::Running))
        };
        let failed = after(S::Running, "_uninstall", Outcome::Failed);
        for (shown, offered) in [
            (opened(detail(S::Running)), UNINSTALLED),
            (opened(failed), BOTH),
            (opened(detail(S::Updating)), NONE),
            (beside, NONE),
        ] {
            assert_eq!(offered_removals(&shown, None), offered, "{:?}", shown.state);
        }
    }

    #[test]
    fn what_left_or_is_leaving_can_go_no_more() {
        use Removal::{RemoveFromLibrary, Uninstall};
        let row = |state| ArrowEntry {
            state,
            ..ArrowEntry::default()
        };
        for (removal, row, expected) in [
            (Uninstall, Some(row(ArrowState::Ready)), true),
            (Uninstall, Some(row(ArrowState::Uninstalling)), false),
            (Uninstall, Some(row(ArrowState::Absent)), false),
            (Uninstall, None, false),
            (RemoveFromLibrary, Some(row(ArrowState::Absent)), true),
            (RemoveFromLibrary, None, false),
        ] {
            let before = ArrowEntry::default();
            let can = can_still_go(removal, Some(&before), row.as_ref());
            assert_eq!(can, expected, "{row:?}");
        }
        assert!(can_still_go(Uninstall, None, None), "it never had a row");
        let unread = ArrowEntry {
            awaits_state: true,
            ..row(ArrowState::Absent)
        };
        assert!(can_still_go(Uninstall, Some(&unread), Some(&unread)));
    }
}
