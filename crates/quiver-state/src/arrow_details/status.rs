use crate::domain::Outcome;
use crate::i18n::{en::arrow, en::design, Key};
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RunState {
    #[default]
    Absent,
    Installing,
    Updating,
    Ready,
    Running,
    Stopping,
    Draining,
    Detached,
    Uninstalling,
    Removed,
    Outdated,
}

impl From<crate::domain::ArrowState> for RunState {
    fn from(state: crate::domain::ArrowState) -> Self {
        use crate::domain::ArrowState as S;
        match state {
            S::Absent => Self::Absent,
            S::Installing => Self::Installing,
            S::Updating => Self::Updating,
            S::Ready => Self::Ready,
            S::Running => Self::Running,
            S::Stopping => Self::Stopping,
            S::Draining => Self::Draining,
            S::Detached => Self::Detached,
            S::Uninstalling => Self::Uninstalling,
            S::Removed => Self::Removed,
            S::Outdated => Self::Outdated,
        }
    }
}

impl RunState {
    pub fn is_busy(self) -> bool {
        matches!(
            self,
            Self::Installing
                | Self::Updating
                | Self::Stopping
                | Self::Draining
                | Self::Uninstalling
        )
    }

    pub fn is_installed(self) -> bool {
        !matches!(self, Self::Absent | Self::Installing | Self::Removed)
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusGlyph {
    Busy,
    Running,
    NeedsAttention,
    UpdateAvailable,
    Ready,
    Inactive,
}

impl StatusGlyph {
    pub fn for_state(
        state: RunState,
        user_installed: bool,
        update_ahead: bool,
    ) -> Self {
        if !user_installed {
            return Self::Inactive;
        }
        if state == RunState::Ready && update_ahead {
            return Self::UpdateAvailable;
        }
        match state {
            RunState::Installing
            | RunState::Updating
            | RunState::Stopping
            | RunState::Draining
            | RunState::Uninstalling => Self::Busy,
            RunState::Running => Self::Running,
            RunState::Detached => Self::NeedsAttention,
            RunState::Outdated => Self::UpdateAvailable,
            RunState::Ready => Self::Ready,
            RunState::Absent | RunState::Removed => Self::Inactive,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArrowStatus {
    pub label: Key,
    pub glyph: StatusGlyph,
}
pub fn compute_status(
    state: RunState,
    user_installed: bool,
    update_ahead: bool,
) -> ArrowStatus {
    let glyph = StatusGlyph::for_state(state, user_installed, update_ahead);
    let label = if !user_installed {
        arrow::STATE_DISCOVERED
    } else if state == RunState::Ready && update_ahead {
        arrow::STATE_OUTDATED
    } else {
        match state {
            RunState::Absent => arrow::STATE_ABSENT,
            RunState::Installing => arrow::STATE_INSTALLING,
            RunState::Ready => arrow::STATE_READY,
            RunState::Outdated => arrow::STATE_OUTDATED,
            RunState::Updating => arrow::STATE_UPDATING,
            RunState::Running => arrow::STATE_RUNNING,
            RunState::Stopping => arrow::STATE_STOPPING,
            RunState::Draining => arrow::STATE_DRAINING,
            RunState::Detached => design::STATUS_NEEDS_ATTENTION,
            RunState::Uninstalling => arrow::STATE_UNINSTALLING,
            RunState::Removed => arrow::STATE_REMOVED,
        }
    };
    ArrowStatus { label, glyph }
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ArrowProblem {
    Detached,
    Failed { detail: Option<String> },
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct LastRunFacts {
    pub method: String,
    pub outcome: Outcome,
    pub failed_step_error: Option<String>,
    pub failed_step_output: Option<String>,
}

pub fn problem_message(
    state: RunState,
    last_return: Option<&LastRunFacts>,
) -> Option<ArrowProblem> {
    if state == RunState::Detached {
        return Some(ArrowProblem::Detached);
    }
    let last = last_return?;
    match last.outcome {
        Outcome::Failed => Some(ArrowProblem::Failed {
            detail: last.failed_step_error.clone(),
        }),
        Outcome::Success | Outcome::Cancelled | Outcome::Unknown => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(
        state: RunState,
        installed: bool,
        ahead: bool,
    ) -> Key {
        compute_status(state, installed, ahead).label
    }

    #[test]
    fn an_arrow_is_installed_from_the_end_of_its_install_until_it_is_removed() {
        for (state, expected) in [
            (RunState::Absent, false),
            (RunState::Removed, false),
            (RunState::Installing, false),
            (RunState::Ready, true),
            (RunState::Outdated, true),
            (RunState::Uninstalling, true),
        ] {
            assert_eq!(state.is_installed(), expected, "{state:?}");
        }
    }

    #[test]
    fn a_row_outside_the_library_is_discovered_whatever_its_state() {
        let status = compute_status(RunState::Running, false, false);
        assert_eq!(status.label, arrow::STATE_DISCOVERED);
        assert_eq!(status.glyph, StatusGlyph::Inactive);
    }

    #[test]
    fn a_ready_row_with_something_ahead_reads_as_update_available() {
        let status = compute_status(RunState::Ready, true, true);
        assert_eq!(status.label, arrow::STATE_OUTDATED);
        assert_eq!(status.glyph, StatusGlyph::UpdateAvailable);
        assert_eq!(label(RunState::Ready, true, false), arrow::STATE_READY);
    }

    #[test]
    fn every_state_maps_to_its_glyph() {
        use RunState::*;
        let glyph = |s| compute_status(s, true, false).glyph;
        for busy in [Installing, Updating, Stopping, Draining, Uninstalling] {
            assert_eq!(glyph(busy), StatusGlyph::Busy);
            assert!(busy.is_busy());
        }
        assert_eq!(glyph(Running), StatusGlyph::Running);
        assert_eq!(glyph(Detached), StatusGlyph::NeedsAttention);
        assert_eq!(glyph(Outdated), StatusGlyph::UpdateAvailable);
        assert_eq!(glyph(Ready), StatusGlyph::Ready);
        assert_eq!(glyph(Absent), StatusGlyph::Inactive);
        assert_eq!(glyph(Removed), StatusGlyph::Inactive);
    }

    #[test]
    fn detached_is_labelled_needs_attention() {
        assert_eq!(
            label(RunState::Detached, true, false),
            design::STATUS_NEEDS_ATTENTION
        );
    }

    #[test]
    fn problem_is_detached_or_a_failed_run() {
        assert_eq!(
            problem_message(RunState::Detached, None),
            Some(ArrowProblem::Detached)
        );
        let failed = LastRunFacts {
            outcome: Outcome::Failed,
            failed_step_error: Some("exit 1".into()),
            ..LastRunFacts::default()
        };
        assert_eq!(
            problem_message(RunState::Ready, Some(&failed)),
            Some(ArrowProblem::Failed {
                detail: Some("exit 1".into())
            })
        );
        for outcome in [Outcome::Success, Outcome::Cancelled, Outcome::Unknown] {
            let ended = LastRunFacts {
                outcome,
                ..LastRunFacts::default()
            };
            assert_eq!(problem_message(RunState::Ready, Some(&ended)), None);
        }
        assert_eq!(problem_message(RunState::Ready, None), None);
    }
}
