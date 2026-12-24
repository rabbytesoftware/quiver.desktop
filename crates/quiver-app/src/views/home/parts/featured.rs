use gpui::prelude::*;
use gpui::{App, ClickEvent, Context, SharedString, Window};
use quiver_state::arrow_details::banner::{Action, ProgressBlock as Progress};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::home::Featured;
use quiver_state::i18n::en::home as text;
use quiver_state::library::ListedArrow;
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    BannerRole, Button, IconButton, IconName, LargeCard, LargeCardFit, ProgressBlock, RoundButton,
};

use crate::model::Route;
use crate::views::banner_controls::BannerControls;
use crate::views::grid_page::content_width;
use crate::views::home::HomeView;
use crate::views::{starting, tiles};

const ID: &str = "home.featured";
const PROGRESS: &str = "home.featured.progress";

pub(super) fn card(
    view: &HomeView,
    listed: &ListedArrow,
    window: &Window,
    cx: &Context<HomeView>,
) -> LargeCard {
    let app = view.app.read(cx);
    let downloads = app.services.downloads.of(&app.services.host.id());
    let featured = Featured::of(listed, &downloads, &app.translator);
    let fit = LargeCardFit::page(content_width(app, window));
    let surface = view.banner.read(cx).surface();
    let controls = BannerControls {
        ink: LargeCard::ink(surface.as_ref()),
        height: fit.control_height,
    };
    let input = TileInput::from_listed(listed);
    let art = tiles::art(&build_tile(&input));
    let (main, beside) = (featured.main.as_ref(), featured.beside.as_ref());
    LargeCard::new(ID, fit, art, surface)
        .source(featured.namespace.clone())
        .description(input.description)
        .children(
            featured
                .block
                .as_ref()
                .map(|block| progress(block, controls)),
        )
        .children(main.map(|action| main_button(view, action, &featured, controls, cx)))
        .children(beside.and_then(|action| icon_button(view, action, &featured, controls, cx)))
        .details(details(view, listed, controls, cx))
}

fn progress(
    block: &Progress,
    controls: BannerControls,
) -> ProgressBlock {
    let (verb, line) = (block.verb.clone(), block.line.clone());
    let reported = probe(PROGRESS, Kind::Other, verb.clone(), true, line.clone());
    ProgressBlock::new(verb, line, block.share.unwrap_or_default())
        .ink(controls.ink)
        .height(controls.height)
        .child(reported)
}

fn main_button(
    view: &HomeView,
    action: &Action,
    featured: &Featured,
    controls: BannerControls,
    cx: &Context<HomeView>,
) -> Button {
    let label = action.label(&view.app.read(cx).translator);
    let role = match action {
        Action::Stop => BannerRole::Stop,
        _ => BannerRole::Main,
    };
    let run = running(view, action, featured);
    controls
        .labelled(id_of(action), role, icon(action), label)
        .on_click(move |_, _, cx| run(cx))
}

fn icon_button(
    view: &HomeView,
    action: &Action,
    featured: &Featured,
    controls: BannerControls,
    cx: &Context<HomeView>,
) -> Option<IconButton> {
    let label = action.label(&view.app.read(cx).translator);
    let run = running(view, action, featured);
    let button = controls
        .icon_only(id_of(action), icon(action)?, label)
        .on_click(move |_, _, cx| run(cx));
    Some(button)
}

fn details(
    view: &HomeView,
    listed: &ListedArrow,
    controls: BannerControls,
    cx: &Context<HomeView>,
) -> RoundButton {
    let label = view.app.read(cx).t(text::OPEN_DETAILS);
    let page = Route::arrow(bare_namespace(&listed.found.namespace));
    let app = view.app.clone();
    let open = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        app.update(cx, |model, cx| model.navigate(page.clone(), cx));
    };
    let (id, icon) = ("home.featured.details", IconName::ArrowUpRight);
    RoundButton::new(id, icon, label, controls.ink, controls.height, open)
}

fn running(
    view: &HomeView,
    action: &Action,
    featured: &Featured,
) -> impl Fn(&mut App) + 'static {
    let (app, action) = (view.app.clone(), action.clone());
    let namespace = featured.namespace.clone();
    move |cx| {
        let host = app.read(cx).services.host.id();
        let request = StartRequest::new(&host, &namespace, action.clone());
        starting::start(&app, request, cx);
    }
}

fn id_of(action: &Action) -> SharedString {
    let name = match action {
        Action::Install => "install",
        Action::Reinstall => "reinstall",
        Action::Update => "update",
        Action::Switch { .. } => "switch",
        Action::Start => "start",
        Action::Stop => "stop",
        Action::Restart => "restart",
        Action::AddToLibrary => "add-to-library",
        Action::Run(_) => "run",
    };
    format!("{ID}.{name}").into()
}

fn icon(action: &Action) -> Option<IconName> {
    match action {
        Action::Install | Action::Reinstall => Some(IconName::DownloadSimple),
        Action::Update | Action::Switch { .. } => Some(IconName::Update),
        Action::Restart => Some(IconName::ArrowClockwise),
        Action::Start => Some(IconName::PlayFill),
        Action::Stop => Some(IconName::StopFill),
        Action::AddToLibrary => Some(IconName::Plus),
        Action::Run(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::core_api::Method;
    use serde_json::json;

    use crate::views::home::HomeView;
    use crate::views::showing::{click, show};
    use crate::views::starting::testing::core_app;

    #[gpui::test]
    async fn both_buttons_of_the_large_card_ask_core(cx: &mut TestAppContext) {
        const FEATURED: &str = "github.com%2Faetherforge%2Fterraria-server%40v1";
        let (app, core) = core_app(cx);
        app.read_with(cx, |app, _| crate::demo::seed(app));
        let paths = [
            format!("/v0/arrow/{FEATURED}"),
            format!("/v0/runtime/{FEATURED}/install"),
        ];
        for path in &paths {
            core.route_status(Method::Post, path, 202, None);
        }
        let host = app.read_with(cx, |app, _| app.services.host.platform());
        let platform = host.unwrap_or_default();
        let detail = json!({
            "namespace": "github.com/aetherforge/terraria-server@v1", "name": "Terraria Server",
            "description": "", "state": "absent", "user_installed": false
        });
        core.route(Method::Get, &paths[0], detail);
        let manifest = json!({
            "namespace": "github.com/aetherforge/terraria-server", "name": "Terraria Server",
            "tags": null, "variables": [], "manifest": {},
            "targets": { platform: {
                "requirements": {"cpu_cores": 1, "memory_gb": 1, "disk_gb": 1}, "methods": null,
                "lifecycle": {"install": [], "update": [], "execute": [], "stop": [], "uninstall": []}
            }}
        });
        core.route(
            Method::Get,
            &format!("/v0/arrow/{FEATURED}/manifest"),
            manifest,
        );
        let shown = app.clone();
        let (_, window) = show(cx, |cx| HomeView::new(shown, cx));
        let buttons = ["home.featured.add-to-library", "home.featured.install"];
        for (button, path) in buttons.into_iter().zip(&paths) {
            click(window, button);
            core.wait_call(Method::Post, path).await;
        }
    }
}
