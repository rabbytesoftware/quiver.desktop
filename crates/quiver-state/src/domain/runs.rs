use super::{ActiveRun, ArrowState, LastReturn};

const OWN_METHOD: char = '_';

impl ActiveRun {
    pub fn method_name(&self) -> &str {
        self.method.trim_start_matches(OWN_METHOD)
    }
}

impl LastReturn {
    pub fn is_of(
        &self,
        job_id: &str,
    ) -> bool {
        self.job_id.as_deref() == Some(job_id)
    }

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
