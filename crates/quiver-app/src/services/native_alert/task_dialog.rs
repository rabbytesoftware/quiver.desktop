use gpui::{App, AsyncWindowContext, PromptButton, PromptLevel, Window};
use quiver_ui::{AlertAnswer, AlertNotice, AlertRequest, AlertSight, OpenAlert, SightFn};

use super::offered::{answer_at, offered};

pub(super) fn ask(
    request: AlertRequest,
    answered: impl FnOnce(Option<AlertAnswer>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let asking = window.spawn(cx, async move |cx| {
        let answer = answer_to(&request, cx).await;
        cx.update(|window, cx| answered(answer, window, cx)).ok();
    });
    asking.detach();
    OpenAlert::default()
}

async fn answer_to(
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
) -> OpenAlert {
    let telling = window.spawn(cx, async move |cx| {
        let sight = sight_of(&notice, cx).await;
        cx.update(|window, cx| on_sight(sight, window, cx)).ok();
    });
    telling.detach();
    OpenAlert::default()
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
