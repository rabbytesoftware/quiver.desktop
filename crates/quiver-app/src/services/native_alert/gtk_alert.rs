use std::cell::Cell;

use gpui::{AsyncWindowContext, Window};
use gtk::glib::prelude::{Cast as _, ObjectExt as _};
use gtk::prelude::{
    DialogExt as _, GtkWindowExt as _, MessageDialogExt as _, StyleContextExt as _, WidgetExt as _,
};
use quiver_ui::{ActiveQuiver as _, AlertAnswer, AlertNotice, AlertRequest, AlertRole, AlertSight};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tokio::sync::oneshot;

use crate::services::{gtk_thread, tone_of};

const DESTRUCTIVE: &str = "destructive-action";
const SUGGESTED: &str = "suggested-action";
const ACCESS_KEYS: &str = "use-underline";

pub(super) async fn ask(
    request: &AlertRequest,
    cx: &mut AsyncWindowContext,
) -> Option<AlertAnswer> {
    let request = request.clone();
    let response = response_to(move || dialog_for(&request), cx).await?;
    Some(answer_of(response))
}

pub(super) async fn tell(
    notice: &AlertNotice,
    cx: &mut AsyncWindowContext,
) -> AlertSight {
    let notice = notice.clone();
    match response_to(move || dialog_telling(&notice), cx).await {
        Some(_) => AlertSight::Seen,
        None => AlertSight::NotShown,
    }
}

async fn response_to(
    dialog: impl FnOnce() -> gtk::MessageDialog + Send + 'static,
    cx: &mut AsyncWindowContext,
) -> Option<gtk::ResponseType> {
    let parent = cx.update(|window, cx| (x11_window(window), tone_of(cx.quiver().mode)));
    let (parent, tone) = parent.ok()?;
    let (reply, answer) = oneshot::channel();
    let posted = gtk_thread::post(Box::new(move || {
        gtk_thread::wear(tone);
        show(&dialog(), parent, reply);
    }));
    if let Err(error) = posted {
        log::warn!("no thread to show an alert on: {error}");
        return None;
    }
    answer.await.ok()
}

fn x11_window(window: &Window) -> Option<u64> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Xlib(handle) => Some(handle.window),
        RawWindowHandle::Xcb(handle) => Some(handle.window.get().into()),
        _ => None,
    }
}

fn show(
    dialog: &gtk::MessageDialog,
    parent: Option<u64>,
    reply: oneshot::Sender<gtk::ResponseType>,
) {
    let reply = Cell::new(Some(reply));
    dialog.connect_response(move |dialog, response| {
        if let Some(reply) = reply.take() {
            reply.send(response).ok();
            dialog.close();
        }
    });
    dialog.realize();
    if let Some(parent) = parent {
        keep_over(dialog, parent);
    }
    dialog.show_all();
    dialog.present();
}

fn dialog_for(request: &AlertRequest) -> gtk::MessageDialog {
    let dialog = dialog_saying(&request.title);
    dialog.set_secondary_text(Some(&request.message));
    add(&dialog, &request.cancel, gtk::ResponseType::Cancel);
    let go = add(&dialog, &request.go, gtk::ResponseType::Accept);
    go.style_context().add_class(look_of(request.role));
    dialog.set_default_response(default_of(request.role));
    dialog
}

fn dialog_telling(notice: &AlertNotice) -> gtk::MessageDialog {
    let dialog = dialog_saying(&notice.line);
    add(&dialog, &notice.agree, gtk::ResponseType::Accept);
    dialog.set_default_response(gtk::ResponseType::Accept);
    dialog
}

fn dialog_saying(line: &str) -> gtk::MessageDialog {
    gtk::MessageDialog::new(
        None::<&gtk::Window>,
        gtk::DialogFlags::MODAL,
        gtk::MessageType::Warning,
        gtk::ButtonsType::None,
        line,
    )
}

fn add(
    dialog: &gtk::MessageDialog,
    label: &str,
    response: gtk::ResponseType,
) -> gtk::Widget {
    let button = dialog.add_button(label, response);
    button.set_property(ACCESS_KEYS, false);
    button
}

fn keep_over(
    dialog: &gtk::MessageDialog,
    parent: u64,
) {
    let Ok(display) = dialog.display().downcast::<gdkx11::X11Display>() else {
        return;
    };
    let parent = gdkx11::X11Window::foreign_new_for_display(&display, parent);
    if let Some(window) = dialog.window() {
        window.set_transient_for(parent.upcast_ref());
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
mod tests {
    use super::*;

    #[test]
    fn only_the_button_goes_ahead_and_escape_or_closing_does_not() {
        for (response, expected) in [
            (gtk::ResponseType::Accept, AlertAnswer::Go),
            (gtk::ResponseType::Cancel, AlertAnswer::Cancel),
            (gtk::ResponseType::DeleteEvent, AlertAnswer::Cancel),
        ] {
            assert_eq!(answer_of(response), expected, "{response:?}");
        }
    }

    #[test]
    fn enter_goes_ahead_unless_something_is_lost() {
        assert_eq!(default_of(AlertRole::Accept), gtk::ResponseType::Accept);
        let losing = default_of(AlertRole::Destructive);
        assert_eq!(losing, gtk::ResponseType::Cancel);
    }
}
