use super::{MethodStep, StepKind, StepTitle};
use crate::arrow_details::banner::{EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use crate::domain::{
    target_for_platform, ArrowDetail, ArrowStepDefinition, ArrowTarget, Exposes, MethodKind,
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

fn from_manifest(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<(String, MethodKind)> {
    let lifecycle = LIFECYCLE
        .into_iter()
        .filter(|method| !steps_of(detail, platform, method).is_empty())
        .map(|method| (method.to_string(), MethodKind::Lifecycle));
    let mut custom: Vec<String> = target_for_platform(&detail.targets, platform)
        .map(|target| target.methods.iter().map(|m| m.name.clone()).collect())
        .unwrap_or_default();
    custom.sort();
    let custom = custom.into_iter().map(|name| (name, MethodKind::Custom));
    lifecycle.chain(custom).collect()
}

pub fn method_names(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<(String, MethodKind)> {
    let Some(methods) = &detail.methods else {
        return from_manifest(detail, platform);
    };
    methods
        .iter()
        .map(|method| (method.name.clone(), method.kind))
        .collect()
}
