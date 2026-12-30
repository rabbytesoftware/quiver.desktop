use super::{ActiveRun, ArrowState, LastReturn};

const OWN_METHOD: char = '_';
const EXECUTE: &str = "_execute";

impl ActiveRun {
    pub fn method_name(&self) -> &str {
        self.method.trim_start_matches(OWN_METHOD)
    }

    pub fn was_opened_by_hand(&self) -> bool {
        self.method == EXECUTE && self.pid.is_some() && self.steps.is_empty()
    }
}

impl LastReturn {
    pub fn method_name(&self) -> &str {
        self.method.trim_start_matches(OWN_METHOD)
    }
}

impl ArrowState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::Installing => "installing",
            Self::Updating => "updating",
            Self::Ready => "ready",
            Self::Running => "running",
            Self::Stopping => "stopping",
            Self::Draining => "draining",
            Self::Detached => "detached",
            Self::Uninstalling => "uninstalling",
            Self::Removed => "removed",
            Self::Outdated => "outdated",
        }
    }

    pub fn has_stopped(self) -> bool {
        matches!(self, Self::Ready | Self::Outdated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_steps, StepStatus};

    #[test]
    fn a_run_is_called_by_its_methods_name_whatever_core_puts_before_it() {
        for (sent, expected) in [
            ("_execute", "execute"),
            ("backup", "backup"),
            ("map_tiles", "map_tiles"),
        ] {
            let run = ActiveRun {
                method: sent.into(),
                ..ActiveRun::default()
            };
            let last = LastReturn {
                method: sent.into(),
                ..LastReturn::default()
            };
            assert_eq!([run.method_name(), last.method_name()], [expected; 2]);
        }
    }

    #[test]
    fn only_a_program_without_steps_was_opened_by_hand() {
        let opened = ActiveRun {
            method: "_execute".into(),
            pid: Some(7),
            ..ActiveRun::default()
        };
        let started = ActiveRun {
            steps: example_steps(&[StepStatus::Running]),
            ..opened.clone()
        };
        let begun = ActiveRun {
            pid: None,
            ..opened.clone()
        };
        let stop = ActiveRun {
            method: "_stop".into(),
            ..opened.clone()
        };
        let runs = [opened, started, begun, stop];
        let found = runs.map(|run| run.was_opened_by_hand());
        assert_eq!(found, [true, false, false, false]);
    }

    #[test]
    fn only_an_installed_arrow_at_rest_has_stopped() {
        use ArrowState as S;
        for (state, expected) in [
            (S::Ready, true),
            (S::Outdated, true),
            (S::Stopping, false),
            (S::Running, false),
            (S::Absent, false),
            (S::Removed, false),
        ] {
            assert_eq!(state.has_stopped(), expected, "{state:?}");
        }
    }
}
