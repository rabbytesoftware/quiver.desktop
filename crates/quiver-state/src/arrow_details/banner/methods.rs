use super::action::{EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use super::custom_methods;
use crate::arrow_details::facts::StepSpec;
use crate::arrow_details::from_detail::step_spec;
use crate::domain::{target_for_platform, ArrowDetail, ArrowStepDefinition, ArrowTarget};

const START: &str = "start";
const LIFECYCLE: [&str; 5] = [INSTALL, UPDATE, EXECUTE, STOP, UNINSTALL];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectedMethod {
    pub name: String,
    pub steps: Vec<StepSpec>,
}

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

pub fn steps_of(
    detail: &ArrowDetail,
    platform: &str,
    method: &str,
) -> Vec<StepSpec> {
    let Some(target) = target_for_platform(&detail.targets, platform) else {
        return Vec::new();
    };
    declared_steps(target, method)
        .iter()
        .map(|step| step_spec(step, platform))
        .collect()
}

pub fn has_execute(
    detail: &ArrowDetail,
    platform: &str,
) -> bool {
    let Some(methods) = &detail.methods else {
        return !steps_of(detail, platform, EXECUTE).is_empty();
    };
    methods.iter().any(|method| method.name == EXECUTE)
}

fn method_names(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<String> {
    if let Some(methods) = &detail.methods {
        return methods.iter().map(|method| method.name.clone()).collect();
    }
    let declared = LIFECYCLE
        .into_iter()
        .filter(|method| !steps_of(detail, platform, method).is_empty())
        .map(str::to_string);
    let custom = custom_methods(detail, platform)
        .into_iter()
        .map(|method| method.name);
    declared.chain(custom).collect()
}

pub fn inspected_methods(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<InspectedMethod> {
    method_names(detail, platform)
        .into_iter()
        .map(|method| InspectedMethod {
            steps: steps_of(detail, platform, &method),
            name: match method.as_str() {
                EXECUTE => START.to_string(),
                _ => method,
            },
        })
        .collect()
}
