use std::cell::RefCell;
use std::rc::{Rc, Weak};

use gpui::{App, AsyncWindowContext, Window};
use quiver_platform::macos::{ask_over, tell_over, HostView, Notice, OpenSheet, Question};
use quiver_platform::Tone;
use quiver_ui::{
    ActiveQuiver as _, AlertAnswer, AlertNotice, AlertRequest, AlertRole, AlertSight, OpenAlert,
    SightFn,
};
use tokio::sync::oneshot;

use crate::services::tone_of;

type Reply = oneshot::Sender<bool>;

pub(super) fn ask(
    request: AlertRequest,
    answered: impl FnOnce(Option<AlertAnswer>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let show = move |parent: &HostView, tone, reply: Reply| {
        ask_over(parent, &question_of(&request), tone, move |goes| {
            reply.send(goes).ok();
        })
    };
    let ended = |goes: Option<bool>, window: &mut Window, cx: &mut App| {
        answered(goes.map(answer_of), window, cx);
    };
    open(show, ended, window, cx)
}

pub(super) fn tell(
    notice: AlertNotice,
    on_sight: SightFn,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let show = move |parent: &HostView, tone, reply: Reply| {
        tell_over(parent, &notice_of(&notice), tone, move |goes| {
            reply.send(goes).ok();
        })
    };
    let ended = |goes: Option<bool>, window: &mut Window, cx: &mut App| {
        on_sight(sight_of(goes), window, cx);
    };
    open(show, ended, window, cx)
}

fn open(
    show: impl FnOnce(&HostView, Tone, Reply) -> Option<OpenSheet> + 'static,
    ended: impl FnOnce(Option<bool>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let sheet = Rc::new(RefCell::new(None));
    let place = Rc::downgrade(&sheet);
    let showing = window.spawn(cx, async move |cx| {
        let goes = end_of(show, &place, cx).await;
        cx.update(|window, cx| ended(goes, window, cx)).ok();
    });
    showing.detach();
    OpenAlert::ended_by(move || drop(sheet))
}

async fn end_of(
    show: impl FnOnce(&HostView, Tone, Reply) -> Option<OpenSheet>,
    place: &Weak<RefCell<Option<OpenSheet>>>,
    cx: &mut AsyncWindowContext,
) -> Option<bool> {
    let ((parent, tone), place) = place_of(cx).zip(place.upgrade())?;
    let (reply, ended) = oneshot::channel();
    place.replace(Some(show(&parent, tone, reply)?));
    drop(place);
    Some(ended.await.unwrap_or(false))
}

fn place_of(cx: &mut AsyncWindowContext) -> Option<(HostView, Tone)> {
    let place = cx.update(|window, cx| (HostView::of(window), tone_of(cx.quiver().mode)));
    let (parent, tone) = place.ok()?;
    Some((parent?, tone))
}

fn answer_of(goes: bool) -> AlertAnswer {
    if goes {
        return AlertAnswer::Go;
    }
    AlertAnswer::Cancel
}

fn sight_of(goes: Option<bool>) -> AlertSight {
    match goes {
        Some(_) => AlertSight::Seen,
        None => AlertSight::NotShown,
    }
}

fn notice_of(notice: &AlertNotice) -> Notice {
    Notice {
        line: notice.line.to_string(),
        agree: notice.agree.to_string(),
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
