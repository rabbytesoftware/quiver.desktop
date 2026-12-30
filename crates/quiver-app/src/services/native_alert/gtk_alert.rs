use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, AsyncWindowContext, Window};
use gtk::gdk::keys::{constants as key, Key};
use gtk::gdk::EventType;
use gtk::glib;
use gtk::glib::prelude::{CastNone as _, ObjectExt as _};
use gtk::prelude::{
    DialogExt as _, GtkWindowExt as _, MessageDialogExt as _, StyleContextExt as _, WidgetExt as _,
    WindowGroupExt as _,
};
use quiver_platform::linux::{keep_over, InputFocus};
use quiver_ui::{
    ActiveQuiver as _, AlertAnswer, AlertNotice, AlertRequest, AlertRole, AlertSight, OpenAlert,
    SightFn,
};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};
use tokio::sync::oneshot;

use super::answer_on_release::AnswerOnRelease;
use super::gtk_shield::{bring_forward, shield_until_it_ends};
use super::shown_words::shown_signal;
use crate::e2e_bridge;
use crate::services::{gtk_thread, tone_of, X11Windows};

type Reply = Rc<RefCell<Option<oneshot::Sender<gtk::ResponseType>>>>;

const WARNING: gtk::MessageType = gtk::MessageType::Warning;
const DESTRUCTIVE: &str = "destructive-action";
const SUGGESTED: &str = "suggested-action";
const ACCESS_KEYS: &str = "use-underline";
const ANSWERING_KEYS: [Key; 6] = [
    key::Return,
    key::KP_Enter,
    key::ISO_Enter,
    key::space,
    key::KP_Space,
    key::Escape,
];
const CLICKS: [EventType; 2] = [EventType::ButtonRelease, EventType::TouchEnd];

pub(super) fn ask(
    request: AlertRequest,
    answered: impl FnOnce(Option<AlertAnswer>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let on_response = |response: Option<_>, window: &mut Window, cx: &mut App| {
        answered(response.map(answer_of), window, cx);
    };
    open(move || dialog_for(&request), on_response, window, cx)
}

pub(super) fn tell(
    notice: AlertNotice,
    on_sight: SightFn,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let on_response = |response, window: &mut Window, cx: &mut App| {
        on_sight(sight_of(response), window, cx);
    };
    open(move || dialog_telling(&notice), on_response, window, cx)
}

fn open(
    dialog: impl FnOnce() -> gtk::MessageDialog + Send + 'static,
    on_response: impl FnOnce(Option<gtk::ResponseType>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> OpenAlert {
    let (forward, asked) = unbounded_channel();
    let dialog = move || {
        let dialog = dialog();
        dialog.connect_map(|dialog| e2e_bridge::signal(&shown_signal(dialog)));
        come_forward_until_let_go(asked, &dialog);
        dialog
    };
    let showing = window.spawn(cx, async move |cx| {
        let response = response_to(dialog, cx).await;
        cx.update(|window, cx| on_response(response, window, cx))
            .ok();
    });
    showing.detach();
    OpenAlert::default().brought_forward_by(move || {
        forward.send(()).ok();
    })
}

fn sight_of(response: Option<gtk::ResponseType>) -> AlertSight {
    match response {
        Some(_) => AlertSight::Seen,
        None => AlertSight::NotShown,
    }
}

fn come_forward_until_let_go(
    mut asked: UnboundedReceiver<()>,
    dialog: &gtk::MessageDialog,
) {
    let dialog = dialog.downgrade();
    glib::MainContext::default().spawn_local(async move {
        while asked.recv().await.is_some() {
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            bring_forward(&dialog);
        }
        if let Some(dialog) = dialog.upgrade() {
            dialog.response(gtk::ResponseType::None);
        }
    });
}

async fn response_to(
    dialog: impl FnOnce() -> gtk::MessageDialog + Send + 'static,
    cx: &mut AsyncWindowContext,
) -> Option<gtk::ResponseType> {
    let parent = cx.update(|window, cx| {
        let id = window.window_handle().window_id();
        (X11Windows::of(id, cx), tone_of(cx.quiver().mode))
    });
    let (parent, tone) = parent.ok()?;
    let (reply, answer) = oneshot::channel();
    let posted = gtk_thread::post(Box::new(move || {
        gtk_thread::wear(tone);
        show_over(&dialog(), parent, reply);
    }));
    if let Err(error) = posted {
        log::warn!("no thread to show an alert on: {error}");
        return None;
    }
    answer.await.ok()
}

pub(in crate::services) fn show_over(
    dialog: &gtk::MessageDialog,
    parent: Option<u32>,
    reply: oneshot::Sender<gtk::ResponseType>,
) {
    answer_when_its_key_is_let_go(dialog, reply);
    dialog.realize();
    if let Some(parent) = parent {
        lay_over(dialog, parent);
        shield_until_it_ends(dialog, parent);
    }
    if parent.is_some_and(is_elsewhere) {
        dialog.set_modal(false);
        dialog.set_focus_on_map(false);
        return dialog.show_all();
    }
    dialog.show_all();
    bring_forward(dialog);
}

fn answer_when_its_key_is_let_go(
    dialog: &gtk::MessageDialog,
    reply: oneshot::Sender<gtk::ResponseType>,
) {
    let answer = Rc::new(RefCell::new(AnswerOnRelease::default()));
    let (pressed, released, left) = (answer.clone(), answer.clone(), answer.clone());
    dialog.connect_key_press_event(move |_, key| {
        if ANSWERING_KEYS.contains(&key.keyval()) {
            let key = key.hardware_keycode();
            pressed.borrow_mut().answering_key_goes_down(key);
        }
        glib::Propagation::Proceed
    });
    let reply = Reply::new(RefCell::new(Some(reply)));
    let (on_release, on_leaving, closing) = (reply.clone(), reply.clone(), reply.clone());
    dialog.connect_key_release_event(move |dialog, key| {
        let key = key.hardware_keycode();
        let response = released.borrow_mut().key_is_let_go(key);
        end_with(response, dialog, &on_release);
        glib::Propagation::Proceed
    });
    dialog.connect_focus_out_event(move |dialog, _| {
        let response = left.borrow_mut().keyboard_is_gone();
        end_with(response, dialog, &on_leaving);
        glib::Propagation::Proceed
    });
    dialog.connect_delete_event(move |dialog, _| {
        if closing.borrow().is_none() {
            return glib::Propagation::Proceed;
        }
        dialog.response(gtk::ResponseType::DeleteEvent);
        glib::Propagation::Stop
    });
    dialog.connect_response(move |dialog, response| {
        if is_a_click() {
            return end_with(Some(response), dialog, &reply);
        }
        let response = answer.borrow_mut().answered_by_key(response);
        end_with(response, dialog, &reply);
    });
}

fn is_a_click() -> bool {
    let kind = gtk::current_event().map(|event| event.event_type());
    kind.is_some_and(|kind| CLICKS.contains(&kind))
}

fn end_with(
    response: Option<gtk::ResponseType>,
    dialog: &gtk::MessageDialog,
    reply: &Reply,
) {
    let Some(response) = response else {
        return;
    };
    let reply = reply.take();
    if let Some(reply) = reply {
        reply.send(response).ok();
        dialog.close();
    }
}

fn is_elsewhere(parent: u32) -> bool {
    let has_the_focus = InputFocus::connect().and_then(|focus| focus.is_inside(parent));
    !has_the_focus.unwrap_or_else(|error| {
        log::warn!("nobody says whether the person is in the window of an alert: {error}");
        false
    })
}

fn dialog_for(request: &AlertRequest) -> gtk::MessageDialog {
    let dialog = dialog_saying(&request.title, WARNING);
    dialog.set_secondary_text(Some(&request.message));
    add_button(&dialog, &request.cancel, gtk::ResponseType::Cancel);
    let go = add_button(&dialog, &request.go, gtk::ResponseType::Accept);
    go.style_context().add_class(look_of(request.role));
    dialog.set_default_response(default_of(request.role));
    dialog
}

fn dialog_telling(notice: &AlertNotice) -> gtk::MessageDialog {
    let dialog = dialog_saying(&notice.title, WARNING);
    dialog.set_secondary_text(notice.message.as_ref().map(AsRef::as_ref));
    add_button(&dialog, &notice.agree, gtk::ResponseType::Accept);
    dialog.set_default_response(gtk::ResponseType::Accept);
    dialog
}

pub(in crate::services) fn dialog_saying(
    line: &str,
    kind: gtk::MessageType,
) -> gtk::MessageDialog {
    let dialog = gtk::MessageDialog::new(
        None::<&gtk::Window>,
        gtk::DialogFlags::MODAL,
        kind,
        gtk::ButtonsType::None,
        line,
    );
    gtk::WindowGroup::new().add_window(&dialog);
    dialog
}

pub(in crate::services) fn add_button(
    dialog: &gtk::MessageDialog,
    label: &str,
    response: gtk::ResponseType,
) -> gtk::Widget {
    let button = dialog.add_button(label, response);
    button.set_property(ACCESS_KEYS, false);
    button
}

fn lay_over(
    dialog: &gtk::MessageDialog,
    parent: u32,
) {
    let window = dialog.window().and_downcast::<gdkx11::X11Window>();
    let Some(id) = window.and_then(|window| window.xid().try_into().ok()) else {
        return log::warn!("an alert has no X11 window to lay over another");
    };
    dialog.display().sync();
    if let Err(error) = keep_over(id, parent) {
        log::warn!("an alert doesn't lie over its window: {error}");
    }
}

fn look_of(role: AlertRole) -> &'static str {
    match role {
        AlertRole::Accept => SUGGESTED,
        AlertRole::Destructive => DESTRUCTIVE,
    }
}

fn default_of(role: AlertRole) -> gtk::ResponseType {
    match role {
        AlertRole::Accept => gtk::ResponseType::Accept,
        AlertRole::Destructive => gtk::ResponseType::Cancel,
    }
}

fn answer_of(response: gtk::ResponseType) -> AlertAnswer {
    match response {
        gtk::ResponseType::Accept => AlertAnswer::Go,
        _ => AlertAnswer::Cancel,
    }
}

#[cfg(test)]
mod tests;
