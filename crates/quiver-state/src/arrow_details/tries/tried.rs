use crate::arrow_details::banner::{method_of, Action, UNINSTALL};
use crate::domain::ArrowDetail;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Tried {
    Action(Action),
    Uninstall,
    RemoveFromLibrary,
}

impl Tried {
    pub(super) fn sends(&self) -> Self {
        match self {
            Self::Action(Action::Restart) => Self::Action(Action::Start),
            Self::Action(Action::Reinstall) => Self::Action(Action::Install),
            other => other.clone(),
        }
    }

    fn method(&self) -> Option<&str> {
        match self {
            Self::Action(Action::Restart) | Self::RemoveFromLibrary => None,
            Self::Action(action) => action.method(),
            Self::Uninstall => Some(UNINSTALL),
        }
    }

    pub fn is_running_in(
        &self,
        detail: &ArrowDetail,
    ) -> bool {
        let runs = [&detail.active_run, &detail.side_run];
        self.method().is_some_and(|method| {
            runs.into_iter()
                .flatten()
                .any(|run| method_of(run) == method)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ActiveRun;

    fn run(method: &str) -> Option<ActiveRun> {
        Some(ActiveRun {
            method: method.into(),
            ..ActiveRun::default()
        })
    }

    #[test]
    fn a_method_that_runs_already_is_known_whatever_run_it_is() {
        let detail = ArrowDetail {
            active_run: run("_execute"),
            side_run: run("backup"),
            ..ArrowDetail::default()
        };
        for (tried, expected) in [
            (Tried::Action(Action::Start), true),
            (Tried::Action(Action::Run("backup".into())), true),
            (Tried::Action(Action::Run("restore".into())), false),
            (Tried::Action(Action::Restart), false),
            (Tried::Action(Action::Stop), false),
            (Tried::Action(Action::AddToLibrary), false),
            (Tried::Uninstall, false),
            (Tried::RemoveFromLibrary, false),
        ] {
            assert_eq!(tried.is_running_in(&detail), expected, "{tried:?}");
        }
    }
}
