use gpui::PromptButton;
use quiver_ui::{AlertAnswer, AlertRequest, AlertRole};

pub(super) type Offered = [(PromptButton, AlertAnswer); 2];

pub(super) fn offered(request: &AlertRequest) -> Offered {
    let go = (PromptButton::ok(request.go.clone()), AlertAnswer::Go);
    let cancel = (
        PromptButton::cancel(request.cancel.clone()),
        AlertAnswer::Cancel,
    );
    match request.role {
        AlertRole::Accept => [go, cancel],
        AlertRole::Destructive => [cancel, go],
    }
}

pub(super) fn answer_at(
    pressed: Option<usize>,
    offered: &Offered,
) -> AlertAnswer {
    let button = pressed.and_then(|place| offered.get(place));
    button.map_or(AlertAnswer::Cancel, |(_, answer)| *answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_takes_the_first_button_and_that_never_loses_anything() {
        let (go, cancel) = (PromptButton::ok("Go"), PromptButton::cancel("Cancel"));
        for (role, buttons, answers) in [
            (
                AlertRole::Accept,
                [&go, &cancel],
                [AlertAnswer::Go, AlertAnswer::Cancel],
            ),
            (
                AlertRole::Destructive,
                [&cancel, &go],
                [AlertAnswer::Cancel, AlertAnswer::Go],
            ),
        ] {
            let offered = offered(&AlertRequest {
                title: "Remove Lab?".into(),
                message: "It is gone.".into(),
                cancel: "Cancel".into(),
                go: "Go".into(),
                role,
            });
            assert_eq!(offered.each_ref().map(|(button, _)| button), buttons);
            let answered = [Some(0), Some(1)].map(|pressed| answer_at(pressed, &offered));
            assert_eq!(answered, answers, "{role:?}");
            assert_eq!(answer_at(None, &offered), AlertAnswer::Cancel);
        }
    }
}
