use super::action::STOP;
use super::methods::steps_of;
use super::Action;
use crate::arrow_details::facts::StepSpec;
use crate::arrow_details::release_variables::RELEASE_VARIABLE_NAMES;
use crate::domain::ArrowDetail;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepPreview {
    pub steps: Vec<String>,
    pub variables: Vec<String>,
}

fn action_steps(
    detail: &ArrowDetail,
    platform: &str,
    action: &Action,
) -> Vec<StepSpec> {
    let Some(method) = action.method() else {
        return Vec::new();
    };
    let steps = steps_of(detail, platform, method);
    match action {
        Action::Restart => {
            let mut all = steps_of(detail, platform, STOP);
            all.extend(steps);
            all
        }
        _ => steps,
    }
}

fn uses(
    steps: &[StepSpec],
    variable: &str,
) -> bool {
    let reference = format!("${{{variable}}}");
    steps.iter().any(|step| step.code.contains(&reference))
}

impl StepPreview {
    pub fn of(
        detail: &ArrowDetail,
        platform: &str,
        action: &Action,
    ) -> Option<Self> {
        let steps = action_steps(detail, platform, action);
        if steps.is_empty() {
            return None;
        }
        let variables = detail
            .variables
            .iter()
            .map(|variable| variable.name.clone())
            .filter(|name| !RELEASE_VARIABLE_NAMES.contains(&name.as_str()))
            .filter(|name| uses(&steps, name))
            .collect();
        Some(Self {
            steps: steps.into_iter().map(|step| step.title).collect(),
            variables,
        })
    }
}
