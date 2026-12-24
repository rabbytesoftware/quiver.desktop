use super::status::RunState;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct StepSpec {
    pub title: String,
    pub step_type: String,
    pub command: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct LifecycleFacts {
    pub install: Vec<StepSpec>,
    pub update: Vec<StepSpec>,
    pub execute: Vec<StepSpec>,
    pub stop: Vec<StepSpec>,
    pub uninstall: Vec<StepSpec>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ArrowFacts {
    pub namespace: String,
    pub name: String,
    pub resolved_ref: String,
    pub state: RunState,
    pub user_installed: bool,
    pub available_ref: Option<String>,
    pub variable_names: Vec<String>,
    pub lifecycle: Option<LifecycleFacts>,
}

impl ArrowFacts {
    pub fn update_ahead(&self) -> bool {
        self.available_ref.is_some()
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    pub fn step(
        title: &str,
        step_type: &str,
    ) -> StepSpec {
        StepSpec {
            title: title.into(),
            step_type: step_type.into(),
            command: None,
        }
    }

    pub fn lifecycle() -> LifecycleFacts {
        LifecycleFacts {
            install: vec![step("Download", "fetch"), step("Extract", "extract")],
            update: vec![step("Download", "fetch")],
            execute: vec![step("Run", "run")],
            stop: vec![step("Signal", "signal")],
            uninstall: vec![step("Remove", "run")],
        }
    }

    pub fn installed(state: RunState) -> ArrowFacts {
        ArrowFacts {
            namespace: "github.com/rabbyte/caddy@stable".into(),
            name: "Caddy".into(),
            user_installed: true,
            state,
            lifecycle: Some(lifecycle()),
            ..ArrowFacts::default()
        }
    }

    pub fn discovered() -> ArrowFacts {
        ArrowFacts {
            user_installed: false,
            ..installed(RunState::Absent)
        }
    }
}
