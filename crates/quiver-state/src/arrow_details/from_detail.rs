use super::facts::{ArrowFacts, LifecycleFacts, StepSpec};
use super::status::{LastRunFacts, RunState};
use crate::domain::{
    target_for_platform, ArrowDetail, ArrowStepDefinition, LastReturn, Overridable, StepStatus,
};

const EVERY_OTHER_PLATFORM: &str = "default";

fn on_platform(
    value: &Overridable<String>,
    platform: &str,
) -> Option<String> {
    let value = match value {
        Overridable::Plain(value) => Some(value),
        Overridable::PerPlatform(values) => values
            .get(platform)
            .or_else(|| values.get(EVERY_OTHER_PLATFORM)),
    };
    value.filter(|value| !value.is_empty()).cloned()
}

fn step_spec(
    step: &ArrowStepDefinition,
    platform: &str,
) -> StepSpec {
    use ArrowStepDefinition as Step;
    let (step_type, base) = match step {
        Step::Run { base, .. } => ("run", base),
        Step::Fetch { base, .. } => ("fetch", base),
        Step::Signal { base, .. } => ("signal", base),
        Step::Dependencies { base } => ("dependencies", base),
        Step::Extract { base } => ("extract", base),
        Step::Portable { base } => ("portable", base),
        Step::Expose { base } => ("expose", base),
        Step::Unexpose { base } => ("unexpose", base),
        Step::Other { base } => ("step", base),
    };
    let command = match step {
        Step::Run { command, .. } => on_platform(command, platform),
        _ => None,
    };
    StepSpec {
        title: base.title.clone(),
        step_type: step_type.into(),
        command,
    }
}

pub fn facts_from_detail(
    detail: &ArrowDetail,
    platform: &str,
) -> ArrowFacts {
    let steps = |steps: &[ArrowStepDefinition]| {
        let steps = steps.iter().map(|step| step_spec(step, platform));
        steps.collect::<Vec<_>>()
    };
    let target = target_for_platform(&detail.targets, platform);
    let available = detail.available.as_ref();
    ArrowFacts {
        namespace: detail.namespace.clone(),
        name: detail.name.clone(),
        resolved_ref: detail.resolved_ref.clone(),
        state: RunState::from(detail.state),
        user_installed: detail.user_installed,
        available_ref: available
            .map(|available| available.reference.clone())
            .filter(|reference| !reference.is_empty()),
        variable_names: detail
            .variables
            .iter()
            .map(|variable| variable.name.clone())
            .collect(),
        lifecycle: target.map(|target| LifecycleFacts {
            install: steps(&target.lifecycle.install),
            update: steps(&target.lifecycle.update),
            execute: steps(&target.lifecycle.execute),
            stop: steps(&target.lifecycle.stop),
            uninstall: steps(&target.lifecycle.uninstall),
        }),
    }
}

pub fn last_run_facts(last: &LastReturn) -> LastRunFacts {
    let failed = last
        .steps
        .iter()
        .find(|step| step.status == StepStatus::Failed);
    LastRunFacts {
        method: last.method.clone(),
        outcome: last.outcome,
        failed_step_error: failed.and_then(|step| step.error.clone()),
        failed_step_output: failed.and_then(|step| step.output.clone()),
    }
}

#[cfg(test)]
#[path = "from_detail_tests.rs"]
mod tests;
