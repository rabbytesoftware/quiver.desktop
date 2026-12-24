use crate::arrow_details::status::RunState;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwitchStep {
    Register,
    Uninstall,
    Remove,
    Install,
}

impl SwitchStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Register => "register",
            Self::Uninstall => "uninstall",
            Self::Remove => "remove",
            Self::Install => "install",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SwitchPlan {
    pub from: String,
    pub to: String,
    pub installed: bool,
}

impl SwitchPlan {
    pub fn steps(&self) -> Vec<SwitchStep> {
        let mut steps = vec![SwitchStep::Register];
        if self.installed {
            steps.push(SwitchStep::Uninstall);
        }
        steps.push(SwitchStep::Remove);
        if self.installed {
            steps.push(SwitchStep::Install);
        }
        steps
    }
}

pub fn can_switch(state: RunState) -> bool {
    matches!(
        state,
        RunState::Absent | RunState::Ready | RunState::Outdated
    )
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SwitchFailure {
    pub step: SwitchStep,
    pub from: String,
    pub to: String,
    pub reason: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct SelectorSwitchState {
    pub active: Option<(String, String)>,
    pub failure: Option<SwitchFailure>,
}

impl SelectorSwitchState {
    pub fn begin(
        &mut self,
        from: &str,
        to: &str,
    ) {
        self.active = Some((from.to_owned(), to.to_owned()));
        self.failure = None;
    }

    pub fn end(
        &mut self,
        failure: Option<SwitchFailure>,
    ) {
        self.active = None;
        self.failure = failure;
    }

    pub fn dismiss(&mut self) {
        self.failure = None;
    }

    pub fn involves_active(
        &self,
        namespace: &str,
    ) -> bool {
        self.active
            .as_ref()
            .is_some_and(|(from, to)| from == namespace || to == namespace)
    }

    pub fn failure_for(
        &self,
        namespace: &str,
    ) -> Option<&SwitchFailure> {
        self.failure
            .as_ref()
            .filter(|f| f.from == namespace || f.to == namespace)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UninstallWatch {
    namespace: String,
    started: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum UninstallProgress {
    Waiting,
    Done,
    Failed(String),
}

impl UninstallWatch {
    pub fn new(namespace: &str) -> Self {
        Self {
            namespace: namespace.to_owned(),
            started: false,
        }
    }

    pub fn inspect(
        &mut self,
        state: Option<RunState>,
    ) -> UninstallProgress {
        let Some(state) = state else {
            return UninstallProgress::Waiting;
        };
        match state {
            RunState::Absent | RunState::Removed => UninstallProgress::Done,
            RunState::Uninstalling => {
                self.started = true;
                UninstallProgress::Waiting
            }
            other if self.started => UninstallProgress::Failed(format!(
                "{} did not finish uninstalling (it is {})",
                self.namespace,
                state_name(other)
            )),
            _ => UninstallProgress::Waiting,
        }
    }
}

fn state_name(state: RunState) -> &'static str {
    match state {
        RunState::Absent => "absent",
        RunState::Installing => "installing",
        RunState::Updating => "updating",
        RunState::Ready => "ready",
        RunState::Running => "running",
        RunState::Stopping => "stopping",
        RunState::Draining => "draining",
        RunState::Detached => "detached",
        RunState::Uninstalling => "uninstalling",
        RunState::Removed => "removed",
        RunState::Outdated => "outdated",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(installed: bool) -> SwitchPlan {
        SwitchPlan {
            from: "a@stable".into(),
            to: "a@v1".into(),
            installed,
        }
    }

    #[test]
    fn an_installed_row_registers_first_then_uninstalls_forgets_and_reinstalls() {
        use SwitchStep::*;
        assert_eq!(plan(true).steps(), [Register, Uninstall, Remove, Install]);
    }

    #[test]
    fn a_row_with_nothing_on_disk_only_registers_and_forgets() {
        use SwitchStep::*;
        assert_eq!(plan(false).steps(), [Register, Remove]);
    }

    #[test]
    fn only_a_row_at_rest_can_switch() {
        use RunState::*;
        for ok in [Absent, Ready, Outdated] {
            assert!(can_switch(ok));
        }
        for busy in [
            Installing,
            Updating,
            Running,
            Stopping,
            Draining,
            Detached,
            Uninstalling,
            Removed,
        ] {
            assert!(!can_switch(busy), "{busy:?}");
        }
    }

    #[test]
    fn the_store_scopes_a_failure_to_its_two_identities() {
        let mut store = SelectorSwitchState::default();
        store.begin("a@stable", "a@v1");
        assert!(store.involves_active("a@v1"));
        assert!(!store.involves_active("b"));
        let failure = SwitchFailure {
            step: SwitchStep::Install,
            from: "a@stable".into(),
            to: "a@v1".into(),
            reason: "boom".into(),
        };
        store.end(Some(failure));
        assert!(store.active.is_none());
        assert!(store.failure_for("a@stable").is_some());
        assert!(store.failure_for("other").is_none());
        store.dismiss();
        assert!(store.failure.is_none());
    }

    #[test]
    fn beginning_a_switch_clears_the_previous_failure() {
        let mut store = SelectorSwitchState::default();
        store.end(Some(SwitchFailure {
            step: SwitchStep::Remove,
            from: "x".into(),
            to: "y".into(),
            reason: String::new(),
        }));
        store.begin("p", "q");
        assert!(store.failure.is_none());
    }

    #[test]
    fn the_uninstall_watch_resolves_at_absent_or_removed_even_if_already_there() {
        assert_eq!(
            UninstallWatch::new("a").inspect(Some(RunState::Absent)),
            UninstallProgress::Done
        );
        assert_eq!(
            UninstallWatch::new("a").inspect(Some(RunState::Removed)),
            UninstallProgress::Done
        );
    }

    #[test]
    fn the_uninstall_watch_fails_when_the_row_settles_elsewhere_after_starting() {
        let mut watch = UninstallWatch::new("a");
        assert_eq!(watch.inspect(None), UninstallProgress::Waiting);
        assert_eq!(
            watch.inspect(Some(RunState::Ready)),
            UninstallProgress::Waiting
        );
        assert_eq!(
            watch.inspect(Some(RunState::Uninstalling)),
            UninstallProgress::Waiting
        );
        assert_eq!(
            watch.inspect(Some(RunState::Ready)),
            UninstallProgress::Failed("a did not finish uninstalling (it is ready)".into())
        );
    }
}
