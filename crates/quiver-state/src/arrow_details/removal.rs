use crate::domain::{is_quiver_own_component, ArrowDetail, ArrowState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    Uninstall,
    RemoveFromLibrary,
}

pub fn offered_removal(
    detail: &ArrowDetail,
    has_job: bool,
) -> Option<Removal> {
    let has_run = detail.active_run.is_some() || detail.side_run.is_some();
    if has_run || has_job || is_quiver_own_component(&detail.namespace) {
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
    use crate::domain::ActiveRun;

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
            assert_eq!(offered_removal(&detail(state), false), offered);
        }
        let browsed = ArrowDetail {
            user_installed: false,
            ..detail(S::Absent)
        };
        assert_eq!(offered_removal(&browsed, false), None);
    }

    #[test]
    fn nothing_is_offered_while_it_is_busy_or_for_quivers_own() {
        let ready = detail(ArrowState::Ready);
        assert_eq!(offered_removal(&ready, true), None);
        let beside = ArrowDetail {
            side_run: Some(ActiveRun::default()),
            ..ready.clone()
        };
        assert_eq!(offered_removal(&beside, false), None);
        let own = ArrowDetail {
            namespace: "github.com/rabbytesoftware/quiver.core@stable".into(),
            ..ready
        };
        assert_eq!(offered_removal(&own, false), None);
    }
}
