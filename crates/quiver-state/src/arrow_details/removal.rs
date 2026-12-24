use crate::arrow_details::banner::has_started;
use crate::domain::{is_quiver_own_component, ArrowDetail, ArrowState, DownloadJob};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    RemoveFromLibrary,
    Uninstall,
}

pub fn offered_removals(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Vec<Removal> {
    let has_run = detail.active_run.is_some() || detail.side_run.is_some();
    if has_run || job.is_some_and(has_started) || is_quiver_own_component(&detail.namespace) {
        return Vec::new();
    }
    let uninstall = match detail.state {
        ArrowState::Ready | ArrowState::Outdated => Some(Removal::Uninstall),
        ArrowState::Absent | ArrowState::Removed => None,
        _ => return Vec::new(),
    };
    let leave = detail.user_installed.then_some(Removal::RemoveFromLibrary);
    leave.into_iter().chain(uninstall).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveRun, DownloadStage};

    fn detail(state: ArrowState) -> ArrowDetail {
        ArrowDetail {
            namespace: "github.com/acme/game@stable".into(),
            user_installed: true,
            state,
            ..ArrowDetail::default()
        }
    }

    #[test]
    fn a_library_arrow_leaves_it_and_what_is_installed_is_uninstalled_too() {
        use ArrowState as S;
        const LEAVE: Removal = Removal::RemoveFromLibrary;
        const UNINSTALL: Removal = Removal::Uninstall;
        for (state, user_installed, offered) in [
            (S::Ready, true, vec![LEAVE, UNINSTALL]),
            (S::Outdated, true, vec![LEAVE, UNINSTALL]),
            (S::Ready, false, vec![UNINSTALL]),
            (S::Absent, true, vec![LEAVE]),
            (S::Removed, true, vec![LEAVE]),
            (S::Absent, false, vec![]),
            (S::Running, true, vec![]),
            (S::Detached, true, vec![]),
            (S::Installing, true, vec![]),
        ] {
            let shown = ArrowDetail {
                user_installed,
                ..detail(state)
            };
            assert_eq!(offered_removals(&shown, None), offered, "{state:?}");
        }
    }

    #[test]
    fn only_steps_that_run_hold_it_back_and_quivers_own_have_none() {
        let ready = detail(ArrowState::Ready);
        let both = vec![Removal::RemoveFromLibrary, Removal::Uninstall];
        for (stage, offered) in [
            (DownloadStage::Queued, both.clone()),
            (DownloadStage::Downloading, both),
            (DownloadStage::Installing, vec![]),
        ] {
            let job = DownloadJob {
                stage,
                ..DownloadJob::default()
            };
            assert_eq!(offered_removals(&ready, Some(&job)), offered);
        }
        let beside = ArrowDetail {
            side_run: Some(ActiveRun::default()),
            ..ready.clone()
        };
        assert_eq!(offered_removals(&beside, None), []);
        let own = ArrowDetail {
            namespace: "github.com/rabbytesoftware/quiver.core@stable".into(),
            ..ready
        };
        assert_eq!(offered_removals(&own, None), []);
    }
}
