use gpui::{AsyncWindowContext, PromptLevel};
use quiver_ui::{AlertAnswer, AlertRequest};

use super::offered::{answer_at, offered};

pub(super) async fn ask(
    request: &AlertRequest,
    cx: &mut AsyncWindowContext,
) -> Option<AlertAnswer> {
    let offered = offered(request);
    let buttons = offered.each_ref().map(|(button, _)| button.clone());
    let (title, message) = (request.title.as_ref(), request.message.as_ref());
    let pressed = cx.update(|window, cx| {
        window.prompt(PromptLevel::Warning, title, Some(message), &buttons, cx)
    });
    Some(answer_at(pressed.ok()?.await.ok(), &offered))
}
