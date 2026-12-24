use gpui::AsyncWindowContext;
use quiver_platform::macos::{ask_over, HostView, Question};
use quiver_ui::{ActiveQuiver as _, AlertAnswer, AlertRequest, AlertRole};
use tokio::sync::oneshot;

use crate::services::tone_of;

pub(super) async fn ask(
    request: &AlertRequest,
    cx: &mut AsyncWindowContext,
) -> Option<AlertAnswer> {
    let parent = cx.update(|window, cx| (HostView::of(window), tone_of(cx.quiver().mode)));
    let (parent, tone) = parent.ok()?;
    let (reply, answer) = oneshot::channel();
    let is_shown = ask_over(&parent?, &question_of(request), tone, move |goes| {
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

fn question_of(request: &AlertRequest) -> Question {
    Question {
        title: request.title.to_string(),
        message: request.message.to_string(),
        cancel: request.cancel.to_string(),
        go: request.go.to_string(),
        is_destructive: request.role == AlertRole::Destructive,
    }
}
