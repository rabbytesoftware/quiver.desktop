use crate::arrow_details::banner::has_started;
use crate::domain::{is_quiver_own_component, ArrowDetail, ArrowState, DownloadJob};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    Uninstall,
    RemoveFromLibrary,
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
        ArrowState::Absent | ArrowState::Removed => {
            detail.user_installed.then_some(Removal::RemoveFromLibrary)
        }
        _ => None,
    }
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
    fn what_is_installed_is_uninstalled_and_the_rest_leaves_the_library() {
        use ArrowState as S;
        for (state, offered) in [
            (S::Ready, Some(Removal::Uninstall)),
            (S::Outdated, Some(Removal::Uninstall)),
            (S::Absent, Some(Removal::RemoveFromLibrary)),
            (S::Removed, Some(Removal::RemoveFromLibrary)),
            (S::Running, None),
            (S::Detached, None),
            (S::Installing, None),
        ] {
            assert_eq!(offered_removal(&detail(state), None), offered);
        }
        let browsed = ArrowDetail {
            user_installed: false,
            ..detail(S::Absent)
        };
        assert_eq!(offered_removal(&browsed, None), None);
    }

    #[test]
    fn only_steps_that_run_hold_it_back_and_quivers_own_have_none() {
        let ready = detail(ArrowState::Ready);
        for (stage, offered) in [
            (DownloadStage::Queued, Some(Removal::Uninstall)),
            (DownloadStage::Downloading, Some(Removal::Uninstall)),
            (DownloadStage::Installing, None),
        ] {
            let job = DownloadJob {
                stage,
                ..DownloadJob::default()
            };
            assert_eq!(offered_removal(&ready, Some(&job)), offered);
        }
        let beside = ArrowDetail {
            side_run: Some(ActiveRun::default()),
            ..ready.clone()
        };
        assert_eq!(offered_removal(&beside, None), None);
        let own = ArrowDetail {
            namespace: "github.com/rabbytesoftware/quiver.core@stable".into(),
            ..ready
        };
        assert_eq!(offered_removal(&own, None), None);
    }
}
