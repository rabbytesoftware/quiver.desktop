use gpui::{AsyncWindowContext, PromptButton, PromptLevel};
use quiver_ui::{AlertAnswer, AlertRequest};

const GO: usize = 0;

pub(super) async fn ask(
    request: &AlertRequest,
    cx: &mut AsyncWindowContext,
) -> Option<AlertAnswer> {
    let buttons = [
        PromptButton::ok(request.go.clone()),
        PromptButton::cancel(request.cancel.clone()),
    ];
    let (title, message) = (request.title.as_ref(), request.message.as_ref());
    let pressed = cx.update(|window, cx| {
        window.prompt(PromptLevel::Warning, title, Some(message), &buttons, cx)
    });
    match pressed.ok()?.await {
        Ok(GO) => Some(AlertAnswer::Go),
        _ => Some(AlertAnswer::Cancel),
    }
}
