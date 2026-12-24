use gpui::{App, AsyncWindowContext, Entity, Window};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::core_api::CoreApi;
use quiver_state::domain::ArrowDetail;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::sidebar::{MenuCommand, MenuLine};
use quiver_state::tile::TileInput;
use quiver_ui::{open_menu, MenuLine as SystemLine};

use crate::model::{AppModel, Route};
use crate::views::starting;
use crate::views::tiles::as_it_stands;

pub(super) fn open(
    card: &TileInput,
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    if !card.user_installed {
        return show(None, card, app, window, cx);
    }
    let services = app.read(cx).services.clone();
    let (host, api) = (services.host.id(), services.api.clone());
    let namespace = card.namespace.clone();
    let read = async move { read(api.as_ref(), &namespace).await };
    let read = services.handle().spawn(read);
    let (card, app) = (card.clone(), app.clone());
    let shown = window.spawn(cx, async move |cx: &mut AsyncWindowContext| {
        let Ok(detail) = read.await else {
            return;
        };
        let detail = detail.as_ref();
        let opened = cx.update(|window, cx| show_on(&host, detail, &card, &app, window, cx));
        if opened.is_err() {
            log::debug!("the window closed before the menu of {}", card.namespace);
        }
    });
    shown.detach();
}

fn show_on(
    host: &str,
    detail: Option<&ArrowDetail>,
    card: &TileInput,
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    if app.read(cx).services.host.id() == host {
        show(detail, card, app, window, cx);
    }
}

async fn read(
    api: &dyn CoreApi,
    namespace: &str,
) -> Option<ArrowDetail> {
    fetch_arrow_detail(api, namespace)
        .await
        .inspect_err(|error| log::warn!("the menu of {namespace} has no actions: {error}"))
        .ok()
}

fn show(
    detail: Option<&ArrowDetail>,
    card: &TileInput,
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    let card = as_it_stands(card.clone(), app, cx);
    let lines = card.menu(detail);
    let translator = app.read(cx).translator;
    let entries = lines
        .iter()
        .map(|line| match line {
            MenuLine::Item(item) => SystemLine::item(item.label.read(&translator)),
            _ => SystemLine::Separator,
        })
        .collect();
    let app = app.clone();
    let pick = move |index: usize, _: &mut Window, cx: &mut App| {
        if let Some(MenuLine::Item(item)) = lines.get(index) {
            carry_out(&item.command, &card, &app, cx);
        }
    };
    open_menu(entries, pick, window, cx);
}

pub(super) fn carry_out(
    command: &MenuCommand,
    card: &TileInput,
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    match command {
        MenuCommand::OpenPage => {
            let page = Route::arrow(card.opens.clone());
            app.update(cx, |model, cx| model.navigate(page, cx));
        }
        MenuCommand::OpenWindow => {
            app.update(cx, |model, cx| model.open_own_window(&card.target(), cx));
        }
        MenuCommand::Run(kind) => starting::run(app, &card.target(), *kind, cx),
        MenuCommand::RunMethod(name) => {
            let host = app.read(cx).services.host.id();
            let request = StartRequest::new(&host, &card.target(), Action::Run(name.clone()));
            starting::start(app, request, cx);
        }
        other => log::warn!("a card has no {other:?} in its menu"),
    }
}
