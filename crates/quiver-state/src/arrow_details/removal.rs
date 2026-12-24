use crate::arrow_details::banner::{has_started, UNINSTALL};
use crate::arrow_details::live::with_live;
use crate::domain::{
    is_quiver_own_component, ArrowDetail, ArrowEntry, ArrowState, DownloadJob, LastReturn, Outcome,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    Uninstall,
    RemoveFromLibrary,
}

fn emptied_the_folder(last: &LastReturn) -> bool {
    last.method_name() == UNINSTALL && last.outcome == Outcome::Success
}

fn may_have_files(detail: &ArrowDetail) -> bool {
    let has_date = detail
        .installed_at
        .as_ref()
        .is_some_and(|at| !at.is_empty());
    let last = detail.last_return.as_ref();
    has_date || last.is_some_and(|last| !emptied_the_folder(last))
}

pub fn offered_removal(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Option<Removal> {
    let has_run = detail.active_run.is_some() || detail.side_run.is_some();
    if has_run || job.is_some_and(has_started) || is_quiver_own_component(&detail.namespace) {
        return None;
    }
    match detail.state {
        ArrowState::Ready | ArrowState::Outdated => Some(Removal::Uninstall),
        ArrowState::Absent | ArrowState::Removed if may_have_files(detail) => {
            Some(Removal::Uninstall)
        }
        ArrowState::Absent | ArrowState::Removed => {
            let can_leave = detail.user_installed && job.is_none();
            can_leave.then_some(Removal::RemoveFromLibrary)
        }
        ArrowState::Installing
        | ArrowState::Updating
        | ArrowState::Running
        | ArrowState::Stopping
        | ArrowState::Draining
        | ArrowState::Detached
        | ArrowState::Uninstalling => None,
    }
}

pub fn offered_removal_of_a_row(
    entry: &ArrowEntry,
    job: Option<&DownloadJob>,
) -> Option<Removal> {
    let kept = ArrowDetail {
        namespace: entry.namespace.clone(),
        user_installed: true,
        ..ArrowDetail::default()
    };
    offered_removal(&with_live(kept, Some(entry)), job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveRun, DownloadStage};
    use ArrowState as S;

    const LEAVE: Option<Removal> = Some(Removal::RemoveFromLibrary);
    const UNINSTALLED: Option<Removal> = Some(Removal::Uninstall);

    fn detail(state: ArrowState) -> ArrowDetail {
        ArrowDetail {
            namespace: "github.com/acme/game@stable".into(),
            user_installed: true,
            state,
            ..ArrowDetail::default()
        }
    }

    fn after(
        method: &str,
        outcome: Outcome,
    ) -> ArrowDetail {
        ArrowDetail {
            last_return: Some(LastReturn {
                method: method.into(),
                outcome,
                ..LastReturn::default()
            }),
            ..detail(S::Absent)
        }
    }

    #[test]
    fn every_state_offers_one_removal_or_none() {
        for (state, offered) in [
            (S::Absent, LEAVE),
            (S::Removed, LEAVE),
            (S::Ready, UNINSTALLED),
            (S::Outdated, UNINSTALLED),
            (S::Installing, None),
            (S::Updating, None),
            (S::Running, None),
            (S::Stopping, None),
            (S::Draining, None),
            (S::Detached, None),
            (S::Uninstalling, None),
        ] {
            assert_eq!(offered_removal(&detail(state), None), offered, "{state:?}");
        }
        let browsed = ArrowDetail {
            user_installed: false,
            ..detail(S::Absent)
        };
        assert_eq!(offered_removal(&browsed, None), None);
    }

    #[test]
    fn what_may_have_left_files_never_leaves_the_library() {
        for (method, outcome, offered) in [
            ("install", Outcome::Failed, UNINSTALLED),
            ("install", Outcome::Cancelled, UNINSTALLED),
            ("install", Outcome::Success, UNINSTALLED),
            ("update", Outcome::Failed, UNINSTALLED),
            ("uninstall", Outcome::Failed, UNINSTALLED),
            ("uninstall", Outcome::Unknown, UNINSTALLED),
            ("uninstall", Outcome::Success, LEAVE),
        ] {
            let shown = after(method, outcome);
            assert_eq!(offered_removal(&shown, None), offered, "{method}");
        }
        for (at, offered) in [("2026-12-17T10:00:00Z", UNINSTALLED), ("", LEAVE)] {
            let cut_off = ArrowDetail {
                installed_at: Some(at.into()),
                ..detail(S::Absent)
            };
            assert_eq!(offered_removal(&cut_off, None), offered, "{at}");
        }
    }

    #[test]
    fn a_row_offers_what_the_page_of_its_arrow_offers() {
        for shown in [
            detail(S::Ready),
            detail(S::Running),
            detail(S::Absent),
            after("install", Outcome::Failed),
            after("uninstall", Outcome::Success),
        ] {
            let row = ArrowEntry {
                namespace: shown.namespace.clone(),
                state: shown.state,
                last_return: shown.last_return.clone(),
                ..ArrowEntry::default()
            };
            let offered = offered_removal(&shown, None);
            assert_eq!(offered_removal_of_a_row(&row, None), offered);
        }
    }

    #[test]
    fn what_a_job_is_about_stays_in_the_library_and_is_uninstalled_only_before_its_steps() {
        for (state, offered) in [(S::Ready, UNINSTALLED), (S::Absent, None)] {
            for (stage, offered) in [
                (DownloadStage::Queued, offered),
                (DownloadStage::Downloading, offered),
                (DownloadStage::Installing, None),
            ] {
                let job = DownloadJob {
                    stage,
                    ..DownloadJob::default()
                };
                assert_eq!(offered_removal(&detail(state), Some(&job)), offered);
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
            assert_eq!(offered_removal(&shown, None), None);
        }
    }
}
