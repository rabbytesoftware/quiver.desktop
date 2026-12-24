use gpui::AsyncWindowContext;
use quiver_platform::macos::{ask_over, tell_over, HostView, Notice, Question};
use quiver_platform::Tone;
use quiver_ui::{ActiveQuiver as _, AlertAnswer, AlertNotice, AlertRequest, AlertRole, AlertSight};
use tokio::sync::oneshot;

use crate::services::tone_of;

pub(super) async fn ask(
    request: &AlertRequest,
    cx: &mut AsyncWindowContext,
) -> Option<AlertAnswer> {
    let (parent, tone) = place_of(cx)?;
    let (reply, answer) = oneshot::channel();
    let is_shown = ask_over(&parent, &question_of(request), tone, move |goes| {
        reply.send(goes).ok();
    });
    if !is_shown {
        return None;
    }
    match answer.await {
        Ok(true) => Some(AlertAnswer::Go),
        _ => Some(AlertAnswer::Cancel),
    }
}

pub(super) async fn tell(
    notice: &AlertNotice,
    cx: &mut AsyncWindowContext,
) -> AlertSight {
    let Some((parent, tone)) = place_of(cx) else {
        return AlertSight::NotShown;
    };
    let (reply, seen) = oneshot::channel();
    let notice = Notice {
        line: notice.line.to_string(),
        agree: notice.agree.to_string(),
    };
    let is_shown = tell_over(&parent, &notice, tone, move || {
        reply.send(()).ok();
    });
    if !is_shown {
        return AlertSight::NotShown;
    }
    seen.await.ok();
    AlertSight::Seen
}

fn place_of(cx: &mut AsyncWindowContext) -> Option<(HostView, Tone)> {
    let place = cx.update(|window, cx| (HostView::of(window), tone_of(cx.quiver().mode)));
    let (parent, tone) = place.ok()?;
    Some((parent?, tone))
}

fn question_of(request: &AlertRequest) -> Question {
    Question {
        title: request.title.to_string(),
        message: request.message.to_string(),
        cancel: request.cancel.to_string(),
        go: request.go.to_string(),
        is_destructive: request.role == AlertRole::Destructive,
    }
}
