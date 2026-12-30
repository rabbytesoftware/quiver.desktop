use gpui::{App, AsyncWindowContext, PromptButton, PromptLevel, Window};
use quiver_platform::windows::{ask_over, QuestionEnd};
use quiver_platform::Notice;
use quiver_ui::{AlertAnswer, AlertNotice, AlertRequest, AlertSight, OpenAlert, SightFn};

use super::notice::notice_of;
use super::question::question_of;
use crate::window::Win32Windows;

pub(super) fn ask(
    request: AlertRequest,
    answered: impl FnOnce(Option<AlertAnswer>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let end = QuestionEnd::default();
    let asked = end.clone();
    let asking = window.spawn(cx, async move |cx| {
        let answer = answer_to(&request, asked, cx).await;
        cx.update(|window, cx| answered(answer, window, cx)).ok();
    });
    asking.detach();
    OpenAlert::ended_by(move || end.end())
}

async fn answer_to(
    request: &AlertRequest,
    end: QuestionEnd,
    cx: &mut AsyncWindowContext,
) -> Option<AlertAnswer> {
    let parent = cx
        .update(|window, cx| Win32Windows::of(window, cx))
        .ok()??;
    let question = question_of(request);
    let asking = cx
        .background_executor()
        .spawn(async move { ask_over(parent, &question, &end) });
    match asking.await {
        Ok(true) => Some(AlertAnswer::Go),
        Ok(false) => Some(AlertAnswer::Cancel),
        Err(error) => {
            log::warn!("{error}");
            None
        }
    }
}

pub(super) fn tell(
    notice: AlertNotice,
    on_sight: SightFn,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let telling = window.spawn(cx, async move |cx| {
        let sight = sight_of(&notice_of(&notice), cx).await;
        cx.update(|window, cx| on_sight(sight, window, cx)).ok();
    });
    telling.detach();
    OpenAlert::default()
}

async fn sight_of(
    notice: &Notice,
    cx: &mut AsyncWindowContext,
) -> AlertSight {
    let message = notice.message.as_deref();
    let agree = [PromptButton::cancel(notice.agree.clone())];
    let shown = cx.update(|window, cx| {
        window.prompt(PromptLevel::Warning, &notice.title, message, &agree, cx)
    });
    let Ok(seen) = shown else {
        return AlertSight::NotShown;
    };
    match seen.await {
        Ok(_) => AlertSight::Seen,
        Err(_) => AlertSight::NotShown,
    }
}
