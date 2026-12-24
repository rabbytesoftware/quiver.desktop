use gpui::AsyncWindowContext;
use quiver_platform::macos::{ask_over, HostView};
use quiver_ui::{ActiveQuiver as _, AlertAnswer, AlertRequest};
use tokio::sync::oneshot;

use super::question::question_of;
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
