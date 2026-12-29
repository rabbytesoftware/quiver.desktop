use super::{MethodStep, StepKind, StepTitle};
use crate::arrow_details::banner::{EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use crate::domain::{
    target_for_platform, ArrowDetail, ArrowMethod, ArrowPort, ArrowStepDefinition, ArrowTarget,
    Exposes, MethodKind,
};

const LIFECYCLE: [&str; 5] = [INSTALL, UPDATE, EXECUTE, STOP, UNINSTALL];

fn declared_steps<'a>(
    target: &'a ArrowTarget,
    method: &str,
) -> &'a [ArrowStepDefinition] {
    match method {
        INSTALL => &target.lifecycle.install,
        UPDATE => &target.lifecycle.update,
        EXECUTE => &target.lifecycle.execute,
        STOP => &target.lifecycle.stop,
        UNINSTALL => &target.lifecycle.uninstall,
        custom => target
            .methods
            .iter()
            .find(|declared| declared.name == custom)
            .map(|declared| declared.steps.as_slice())
            .unwrap_or_default(),
    }
}

fn adds(exposes: &Exposes) -> Vec<MethodStep> {
    let apps = exposes
        .desktop
        .iter()
        .map(|entry| StepTitle::AddsApp(entry.name.clone()));
    let commands = exposes
        .cli
        .iter()
        .map(|entry| StepTitle::AddsCommand(entry.name.clone()));
    apps.chain(commands)
        .map(|title| MethodStep::added_by_core(StepKind::Expose, title))
        .collect()
}

fn takes_off(exposes: &Exposes) -> Option<MethodStep> {
    let has_added = !exposes.cli.is_empty() || !exposes.desktop.is_empty();
    has_added.then(|| MethodStep::added_by_core(StepKind::Unexpose, StepTitle::RemovesAdded))
}

pub fn step_at<'a>(
    target: &'a ArrowTarget,
    method: &str,
    index: usize,
) -> Option<&'a ArrowStepDefinition> {
    declared_steps(target, method).get(index)
}

fn steps_that_run<'a>(
    target: &'a ArrowTarget,
    method: &str,
) -> &'a [ArrowStepDefinition] {
    match declared_steps(target, method) {
        [] if method == UPDATE => &target.lifecycle.install,
        steps => steps,
    }
}

pub fn ports_of(
    detail: &ArrowDetail,
    platform: &str,
    method: &str,
) -> Vec<String> {
    let Some(target) = target_for_platform(&detail.targets, platform) else {
        return Vec::new();
    };
    let steps = steps_that_run(target, method);
    let is_used = |port: &&ArrowPort| steps.iter().any(|step| step.names(&port.name));
    let ports = detail.netbridge.iter().filter(is_used);
    ports.map(|port| port.name.clone()).collect()
}

pub fn custom_methods<'a>(
    detail: &'a ArrowDetail,
    platform: &str,
) -> Vec<&'a ArrowMethod> {
    let target = target_for_platform(&detail.targets, platform);
    let methods = target.into_iter().flat_map(|target| &target.methods);
    let mut methods: Vec<&ArrowMethod> = methods.filter(|it| !it.steps.is_empty()).collect();
    methods.sort_by(|one, other| one.name.cmp(&other.name));
    methods
}

pub fn steps_of(
    detail: &ArrowDetail,
    platform: &str,
    method: &str,
) -> Vec<MethodStep> {
    let Some(target) = target_for_platform(&detail.targets, platform) else {
        return Vec::new();
    };
    let declared = declared_steps(target, method)
        .iter()
        .map(|step| MethodStep::declared(step, platform));
    match method {
        INSTALL | UPDATE => declared.chain(adds(&target.exposes)).collect(),
        UNINSTALL => takes_off(&target.exposes)
            .into_iter()
            .chain(declared)
            .collect(),
        _ => declared.collect(),
    }
}

pub fn method_names(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<(String, MethodKind)> {
    let lifecycle = LIFECYCLE
        .into_iter()
        .filter(|method| !steps_of(detail, platform, method).is_empty())
        .map(|method| (method.to_string(), MethodKind::Lifecycle));
    let custom = custom_methods(detail, platform).into_iter();
    let custom = custom.map(|method| (method.name.clone(), MethodKind::Custom));
    lifecycle.chain(custom).collect()
}
