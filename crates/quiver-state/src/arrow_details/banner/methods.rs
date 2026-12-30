use super::action::EXECUTE;
use crate::arrow_details::steps::{custom_methods, steps_of};
use crate::domain::{ArrowDetail, ArrowMethod, ArrowState, ArrowStepDefinition};

pub fn has_execute(
    detail: &ArrowDetail,
    platform: &str,
) -> bool {
    detail
        .startable
        .unwrap_or_else(|| !steps_of(detail, platform, EXECUTE).is_empty())
}

fn is_available(
    method: &ArrowMethod,
    state: ArrowState,
) -> bool {
    let has_interface = method.steps.iter().any(ArrowStepDefinition::has_interface);
    match state {
        ArrowState::Outdated => method.available_in.contains(&ArrowState::Ready),
        ArrowState::Running if has_interface => false,
        state => method.available_in.contains(&state),
    }
}

pub fn available_methods(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<String> {
    let methods = custom_methods(detail, platform).into_iter();
    methods
        .filter(|method| is_available(method, detail.state))
        .map(|method| method.name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::arrow_details::banner::example_game::{game, PLATFORM};

    #[test]
    fn what_is_known_of_the_row_comes_before_the_steps() {
        let without_steps = ArrowDetail::default();
        let with_steps = game(ArrowState::Ready);
        for (startable, detail, expected) in [
            (None, &with_steps, true),
            (None, &without_steps, false),
            (Some(false), &with_steps, false),
            (Some(true), &without_steps, true),
        ] {
            let detail = ArrowDetail {
                startable,
                ..detail.clone()
            };
            assert_eq!(has_execute(&detail, PLATFORM), expected, "{startable:?}");
        }
    }

    #[test]
    fn a_method_with_an_interface_never_runs_beside_the_arrow() {
        let method = |interface: serde_json::Value| ArrowMethod {
            name: "map".into(),
            description: String::new(),
            available_in: vec![ArrowState::Ready, ArrowState::Running],
            steps: serde_json::from_value(json!([{
                "type": "run", "title": "", "command": "map", "elevated": false,
                "timeout": "", "ui": interface
            }]))
            .unwrap(),
        };
        let (plain, shown) = (method(json!(null)), method(json!({"title": "Map"})));
        let states = [
            ArrowState::Ready,
            ArrowState::Outdated,
            ArrowState::Running,
            ArrowState::Absent,
        ];
        let offered = |method| states.map(|state| is_available(method, state));
        assert_eq!(offered(&plain), [true, true, true, false]);
        assert_eq!(offered(&shown), [true, true, false, false]);
    }
}
