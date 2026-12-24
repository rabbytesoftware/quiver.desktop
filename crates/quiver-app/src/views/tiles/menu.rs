use gpui::{App, AsyncWindowContext, Entity, Window};
use quiver_state::arrow_details::banner::{custom_methods, Action};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::{facts_from_detail, ArrowFacts};
use quiver_state::core_api::CoreApi;
use quiver_state::domain::{is_quiver_own_component, ArrowDetail};
use quiver_state::namespace::bare_namespace;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::sidebar::{ArrowMenu, MenuCommand, MenuLine};
use quiver_state::tile::TileInput;
use quiver_ui::{open_menu, MenuLine as SystemLine};

use crate::model::{AppModel, Route};
use crate::views::starting;

pub(super) fn open(
    card: &TileInput,
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    if !card.user_installed {
        let can_add = !is_quiver_own_component(&card.namespace);
        return show(ArrowMenu::of_found_card(can_add), card, app, window, cx);
    }
    let services = app.read(cx).services.clone();
    let (api, handle) = (services.api.clone(), services.handle().clone());
    let namespace = card.namespace.clone();
    let read = handle.spawn(async move { read(api.as_ref(), &namespace).await });
    let (card, app) = (card.clone(), app.clone());
    let platform = card.host_platform.clone().unwrap_or_default();
    let shown = window.spawn(cx, async move |cx: &mut AsyncWindowContext| {
        let detail = read.await.ok().flatten();
        let lines = lines(detail.as_ref(), &card, &platform);
        cx.update(|window, cx| show(lines, &card, &app, window, cx))
            .ok();
    });
    shown.detach();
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

fn lines(
    detail: Option<&ArrowDetail>,
    card: &TileInput,
    platform: &str,
) -> Vec<MenuLine> {
    let as_shown = ArrowFacts {
        namespace: card.namespace.clone(),
        state: card.state.unwrap_or_default(),
        user_installed: true,
        ..ArrowFacts::default()
    };
    let facts = detail.map_or(as_shown, |detail| facts_from_detail(detail, platform));
    let methods = detail.map_or_else(Vec::new, |detail| methods_now(detail, platform));
    let menu = ArrowMenu {
        facts: &facts,
        methods: &methods,
        interface: card.interface,
    };
    reachable(menu.of_card())
}

fn methods_now(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<String> {
    custom_methods(detail, platform)
        .into_iter()
        .filter(|method| method.is_available_in(detail.state))
        .map(|method| method.name)
        .collect()
}

fn reachable(lines: Vec<MenuLine>) -> Vec<MenuLine> {
    let mut kept: Vec<MenuLine> = Vec::new();
    for line in lines {
        let is_kept = match &line {
            MenuLine::Item(item) => is_reachable(&item.command),
            MenuLine::Separator => !matches!(kept.last(), None | Some(MenuLine::Separator)),
            MenuLine::Heading(_) | MenuLine::Submenu(..) => false,
        };
        if is_kept {
            kept.push(line);
        }
    }
    if kept.last() == Some(&MenuLine::Separator) {
        kept.pop();
    }
    kept
}

fn is_reachable(command: &MenuCommand) -> bool {
    matches!(
        command,
        MenuCommand::OpenPage | MenuCommand::Run(_) | MenuCommand::RunMethod(_)
    )
}

fn show(
    lines: Vec<MenuLine>,
    card: &TileInput,
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    let translator = app.read(cx).translator;
    let entries = lines
        .iter()
        .map(|line| match line {
            MenuLine::Item(item) => SystemLine::item(item.label.read(&translator)),
            _ => SystemLine::Separator,
        })
        .collect();
    let (namespace, app) = (card.namespace.clone(), app.clone());
    let pick = move |index: usize, _: &mut Window, cx: &mut App| {
        if let Some(MenuLine::Item(item)) = lines.get(index) {
            carry_out(&item.command, &namespace, &app, cx);
        }
    };
    open_menu(entries, pick, window, cx);
}

fn carry_out(
    command: &MenuCommand,
    namespace: &str,
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    match command {
        MenuCommand::OpenPage => {
            let page = Route::arrow(bare_namespace(namespace));
            app.update(cx, |model, cx| model.navigate(page, cx));
        }
        MenuCommand::Run(kind) => starting::run(app, namespace, *kind, cx),
        MenuCommand::RunMethod(name) => {
            let host = app.read(cx).services.host.id();
            let request = StartRequest::new(&host, namespace, Action::Run(name.clone()));
            starting::start(app, request, cx);
        }
        _ => {}
    }
}
