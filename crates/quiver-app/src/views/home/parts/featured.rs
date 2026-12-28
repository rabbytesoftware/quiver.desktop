use gpui::prelude::*;
use gpui::{App, ClickEvent, Context, SharedString, Window};
use quiver_state::arrow_details::banner::{Action, ProgressBlock as Progress};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::home::Featured;
use quiver_state::i18n::en::home as text;
use quiver_state::library::ListedArrow;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    tooltip, ArtLook, BannerNotice, BannerRole, Button, IconButton, IconName, LargeCard,
    LargeCardFit, ProgressBlock, RoundButton,
};

use crate::model::OpenedCard;
use crate::views::banner_controls::{action_icon, BannerControls};
use crate::views::grid_page::content_width;
use crate::views::home::HomeView;
use crate::views::hosted::hosted;
use crate::views::{starting, tiles};

const ID: &str = "home.featured";
const PROGRESS: &str = "home.featured.progress";
const NOTICE: &str = "home.featured.notice";

pub(super) fn card(
    view: &HomeView,
    listed: &ListedArrow,
    window: &Window,
    cx: &Context<HomeView>,
) -> LargeCard {
    let app = view.app.read(cx);
    let downloads = app.services.downloads.of(&app.services.host.id());
    let name_of = |namespace: &str| app.services.arrows.name_of(namespace);
    let platform = app.services.host.platform().unwrap_or_default();
    let featured = Featured::of(listed, &downloads, name_of, &platform, &app.translator);
    let fit = LargeCardFit::page(content_width(app, window));
    let surface = view.banner.read(cx).surface();
    let input = TileInput::from_listed(listed);
    let art = tiles::art(&build_tile(&input));
    let controls = BannerControls {
        ink: LargeCard::ink(&art, surface, cx),
    };
    let (size, ink) = (fit.description, controls.ink);
    let notice = featured.notice.as_ref();
    let notice = notice.map(|notice| BannerNotice::new(NOTICE, notice.line.clone(), size, ink));
    let (main, block) = (featured.main.as_ref(), featured.block.as_ref());
    let at_first = main.filter(|_| block.is_none());
    let icons = main.filter(|_| block.is_some());
    let icons = icons.into_iter().chain(&featured.beside);
    let place = format!("{ID}:{}", input.opens);
    let host = app.services.host.id();
    let opened = tiles::opened(&host, &input, place, ArtLook::Banner);
    LargeCard::new(ID, fit, art, surface)
        .perch(app.perch_of(&opened))
        .source(hosted(&featured.namespace))
        .description(input.description)
        .notice(notice)
        .children(block.map(|block| progress(block, controls)))
        .children(at_first.map(|action| main_button(view, action, &featured, controls, cx)))
        .children(icons.filter_map(|action| icon_button(view, action, &featured, controls, cx)))
        .details(details(view, opened, controls, cx))
}

fn progress(
    block: &Progress,
    controls: BannerControls,
) -> ProgressBlock {
    let (verb, line) = (block.verb.clone(), block.line.clone());
    let reported = probe(PROGRESS, Kind::Other, verb.clone(), true, line.clone());
    ProgressBlock::new(verb, line, block.share.unwrap_or_default())
        .keeping_end(block.kept_end.clone())
        .ink(controls.ink)
        .tooltip(PROGRESS, tooltip(block.details.clone()))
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
        .labelled(id_of(action), role, action_icon(action), label)
        .disabled(featured.is_off(action))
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
        .icon_only(id_of(action), action_icon(action)?, label)
        .disabled(featured.is_off(action))
        .on_click(move |_, _, cx| run(cx));
    Some(button)
}

fn details(
    view: &HomeView,
    opened: OpenedCard,
    controls: BannerControls,
    cx: &Context<HomeView>,
) -> RoundButton {
    let label = view.app.read(cx).t(text::OPEN_DETAILS);
    let app = view.app.clone();
    let open = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        app.update(cx, |model, cx| model.open_card(opened.clone(), cx));
    };
    let (id, icon) = ("home.featured.details", IconName::ArrowUpRight);
    RoundButton::new(id, icon, label, controls.ink, open)
}

fn running(
    view: &HomeView,
    action: &Action,
    featured: &Featured,
) -> impl Fn(&mut App) + 'static {
    let (app, action) = (view.app.clone(), action.clone());
    let (namespace, name) = (featured.namespace.clone(), featured.name.clone());
    move |cx| {
        let host = app.read(cx).services.host.id();
        let request = StartRequest::new(&host, &namespace, action.clone()).named(&name);
        starting::start(&app, request, cx);
    }
}

fn id_of(action: &Action) -> SharedString {
    format!("{ID}.{}", action.id()).into()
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
        let (app, core) = core_app(cx).await;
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
