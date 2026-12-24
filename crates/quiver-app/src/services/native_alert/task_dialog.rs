use gpui::{App, AsyncWindowContext, PromptButton, PromptLevel, Window};
use quiver_ui::{AlertAnswer, AlertNotice, AlertRequest, AlertSight, OpenNotice, SightFn};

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

pub(super) fn tell(
    notice: AlertNotice,
    on_sight: SightFn,
    window: &mut Window,
    cx: &mut App,
) -> OpenNotice {
    let telling = window.spawn(cx, async move |cx| {
        let sight = sight_of(&notice, cx).await;
        cx.update(|window, cx| on_sight(sight, window, cx)).ok();
    });
    telling.detach();
    OpenNotice::default()
}

async fn sight_of(
    notice: &AlertNotice,
    cx: &mut AsyncWindowContext,
) -> AlertSight {
    let agree = [PromptButton::cancel(notice.agree.clone())];
    let shown =
        cx.update(|window, cx| window.prompt(PromptLevel::Warning, &notice.line, None, &agree, cx));
    let Ok(seen) = shown else {
        return AlertSight::NotShown;
    };
    match seen.await {
        Ok(_) => AlertSight::Seen,
        Err(_) => AlertSight::NotShown,
    }
}
