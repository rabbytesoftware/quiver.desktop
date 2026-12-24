use gpui::{App, AppContext as _, Entity};
use quiver_state::arrow_app::{ClosedWindow, CoreView, WindowCommand};
use quiver_state::arrow_details::ArrowActionKind;
use quiver_state::i18n::en::arrowapp;
use quiver_state::i18n::Params;
use quiver_state::observable::Store;
use quiver_ui::ToastKind;

use super::window_header::WindowHeader;
use super::OwnWindows;
use crate::model::AppModel;
use crate::views::starting;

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

fn shown_core(model: &AppModel) -> (String, CoreView) {
    let services = &model.services;
    let core = CoreView::of(services.status.status(), &services.arrows);
    (services.host.id(), core)
}

fn follow_core(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    let model = app.read(cx);
    if model.hosting.is_empty() {
        return;
    }
    let (host, core) = shown_core(model);
    let commands = app.update(cx, |model, _| model.hosting.follow(&host, &core));
    for command in commands {
        carry_out(command, app, cx);
    }
}

pub fn open_own_window(
    app: &Entity<AppModel>,
    arrow: &str,
    cx: &mut App,
) {
    let (host, core) = shown_core(app.read(cx));
    let command = app.update(cx, |model, _| {
        model.hosting.open_own_window(&host, &core, arrow)
    });
    if let Some(command) = command {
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
    let title = app.read(cx).services.arrows.name_of(arrow);
    let (shown, failing) = (app.clone(), app.clone());
    let (named, failed) = (arrow.to_owned(), arrow.to_owned());
    OwnWindows::open(
        cx,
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

pub(super) fn closed_by_person(
    app: &Entity<AppModel>,
    arrow: &str,
    cx: &mut App,
) {
    let (host, core) = shown_core(app.read(cx));
    let closed = app.update(cx, |model, _| {
        model.hosting.closed_by_person(&host, &core, arrow)
    });
    if closed == ClosedWindow::StopArrow {
        starting::run(app, arrow, ArrowActionKind::Stop, cx);
    }
}

#[cfg(test)]
mod tests;
