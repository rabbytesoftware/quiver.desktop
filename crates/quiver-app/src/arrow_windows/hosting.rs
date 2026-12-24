use gpui::{App, AppContext as _, Entity};
use quiver_state::arrow_app::{ClosedWindow, WindowCommand};
use quiver_state::arrow_details::banner::Action;
use quiver_state::i18n::en::arrowapp;
use quiver_state::i18n::Params;
use quiver_state::observable::Store;
use quiver_ui::{AlertNotice, ToastKind};

use super::window_header::WindowHeader;
use super::OwnWindows;
use crate::model::AppModel;
use crate::views::starting;

const MOST_TOASTS_WAITING: usize = 5;

pub fn host_arrows(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    let services = app.read(cx).services.clone();
    follow_changes(app, services.arrows.store(), cx);
    follow_changes(app, services.status.store(), cx);
    follow_changes(app, services.host.store(), cx);
    cx.observe(app, |app, cx| follow_core(&app, cx)).detach();
}

fn follow_changes<T: 'static>(
    app: &Entity<AppModel>,
    store: &Store<T>,
    cx: &App,
) {
    let (app, mut changes) = (app.clone(), store.subscribe());
    cx.spawn(async move |cx| {
        while changes.changed().await.is_ok() {
            if cx.update(|cx| follow_core(&app, cx)).is_err() {
                break;
            }
        }
    })
    .detach();
}

fn follow_core(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    let model = app.read(cx);
    if model.hosting.is_empty() {
        return;
    }
    let (host, core) = model.shown_core();
    let commands = app.update(cx, |model, _| model.hosting.follow(&host, &core));
    for command in commands {
        carry_out(command, app, cx);
    }
}

fn carry_out(
    command: WindowCommand,
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    match command {
        WindowCommand::Open(arrow) => open(app, &arrow, cx),
        WindowCommand::BringForward(arrow) => drop(OwnWindows::bring_forward(cx, &arrow)),
        WindowCommand::Reload(arrow) => OwnWindows::reload(cx, &arrow),
        WindowCommand::Close(arrow) => OwnWindows::close(cx, &arrow),
    }
}

fn open(
    app: &Entity<AppModel>,
    arrow: &str,
    cx: &mut App,
) {
    let services = &app.read(cx).services;
    let (host, title) = (services.host.id(), services.arrows.name_of(arrow));
    let (shown, failing) = (app.clone(), app.clone());
    let (named, failed) = (arrow.to_owned(), arrow.to_owned());
    OwnWindows::open(
        cx,
        &host,
        arrow,
        &title,
        |_, cx| cx.new(|cx| WindowHeader::new(shown, named, cx)).into(),
        move |cx| window_failed(&failing, &failed, cx),
    );
}

fn window_failed(
    app: &Entity<AppModel>,
    arrow: &str,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        let host = model.services.host.id();
        model.hosting.window_failed(&host, arrow);
        let name = model.services.arrows.name_of(arrow);
        let words = Params::new().with("name", name);
        let line = model.translator.t_with(arrowapp::WINDOW_FAILED, &words);
        model.show_toast(ToastKind::Error, line, cx);
    });
}

pub(super) fn not_saved(
    app: &Entity<AppModel>,
    file: &str,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        if model.toasts_waiting() >= MOST_TOASTS_WAITING {
            log::warn!("too many files weren't saved to show each: {file:?}");
            return;
        }
        let line = not_saved_line(model, file);
        model.show_toast_in_turn(ToastKind::Error, line, cx);
    });
}

pub(super) fn not_saved_notice(
    app: &Entity<AppModel>,
    file: &str,
    cx: &App,
) -> AlertNotice {
    let model = app.read(cx);
    AlertNotice {
        line: not_saved_line(model, file).into(),
        agree: model.translator.t(arrowapp::DIALOG_AGREE).into(),
    }
}

fn not_saved_line(
    model: &AppModel,
    file: &str,
) -> String {
    let words = Params::new().with("name", file.to_owned());
    model.translator.t_with(arrowapp::NOT_SAVED, &words)
}

pub(super) fn closed_by_person(
    app: &Entity<AppModel>,
    arrow: &str,
    cx: &mut App,
) {
    let (host, core) = app.read(cx).shown_core();
    let closed = app.update(cx, |model, _| {
        model.hosting.closed_by_person(&host, &core, arrow)
    });
    if closed == ClosedWindow::StopArrow {
        starting::act(app, arrow, Action::Stop, cx);
    }
}

#[cfg(test)]
mod tests;
