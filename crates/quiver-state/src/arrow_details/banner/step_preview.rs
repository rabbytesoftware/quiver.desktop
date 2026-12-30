use super::action::STOP;
use super::Action;
use crate::arrow_details::steps::{steps_of, MethodStep, StepLine};
use crate::arrow_details::variable_form::settable;
use crate::domain::ArrowDetail;
use crate::i18n::Translator;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepPreview {
    pub steps: Vec<StepLine>,
    pub variables: Vec<String>,
}

fn action_steps(
    detail: &ArrowDetail,
    platform: &str,
    action: &Action,
) -> Vec<MethodStep> {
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

fn read_by(
    detail: &ArrowDetail,
    steps: &[MethodStep],
) -> Vec<String> {
    settable(detail)
        .map(|variable| variable.name.clone())
        .filter(|name| steps.iter().any(|step| step.uses(name)))
        .collect()
}

pub fn variables_read(
    detail: &ArrowDetail,
    platform: &str,
    action: &Action,
) -> Vec<String> {
    read_by(detail, &action_steps(detail, platform, action))
}

impl StepPreview {
    pub fn of(
        detail: &ArrowDetail,
        platform: &str,
        action: &Action,
        tr: &Translator,
    ) -> Option<Self> {
        let steps = action_steps(detail, platform, action);
        if steps.is_empty() {
            return None;
        }
        Some(Self {
            steps: steps.iter().map(|step| step.line(tr)).collect(),
            variables: read_by(detail, &steps),
        })
    }
}
