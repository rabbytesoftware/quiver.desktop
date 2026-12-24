use gpui::prelude::*;
use gpui::{Context, Hsla, SharedString, Window};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::home::Featured;
use quiver_state::i18n::en::home as text;
use quiver_state::library::ListedArrow;
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    tooltip, BannerRole, Button, ButtonSize, ButtonTone, Icon, IconButton, IconButtonLook,
    IconName, LargeCard, LargeCardFit, ProgressBlock, RoundButton,
};

use crate::model::Route;
use crate::views::grid_page::content_width;
use crate::views::home::HomeView;
use crate::views::{starting, tiles};

const ID: &str = "home.featured";

pub(super) fn card(
    view: &HomeView,
    listed: &ListedArrow,
    window: &Window,
    cx: &mut Context<HomeView>,
) -> LargeCard {
    let app = view.app.read(cx);
    let downloads = app.services.downloads.of(&app.services.host.id());
    let featured = Featured::of(listed, &downloads, &app.translator);
    let fit = LargeCardFit::page(content_width(app, window));
    let input = TileInput::from_listed(listed);
    let banner = input.banner.clone();
    let surface = view
        .banner
        .update(cx, |shown, cx| shown.follow(banner.as_deref(), cx));
    let ink = LargeCard::ink(surface.as_ref());
    let art = tiles::art(&build_tile(&input));
    let height = fit.control_height;
    let progress = featured.block.as_ref().map(|block| {
        let share = block.share.unwrap_or_default();
        ProgressBlock::new(block.verb.clone(), block.line.clone(), share)
            .ink(ink)
            .height(height)
            .child(probe(
                "home.featured.progress",
                Kind::Other,
                block.verb.clone(),
                true,
                block.line.clone(),
            ))
    });
    let main = featured
        .main
        .as_ref()
        .map(|action| main_button(view, action, &featured, ink, height, cx));
    let beside = featured
        .beside
        .as_ref()
        .map(|action| icon_button(view, action, &featured, ink, height, cx));
    LargeCard::new(ID, fit, art, surface)
        .source(featured.namespace.clone())
        .description(input.description)
        .children(progress)
        .children(main)
        .children(beside)
        .child(details(view, listed, ink, height, cx))
}

fn main_button(
    view: &HomeView,
    action: &Action,
    featured: &Featured,
    ink: Hsla,
    height: f32,
    cx: &Context<HomeView>,
) -> Button {
    let label = action.label(&view.app.read(cx).translator);
    let id = id_of(action);
    let role = match action {
        Action::Stop => BannerRole::Stop,
        _ => BannerRole::Main,
    };
    let run = running(view, action, featured);
    Button::new(id.clone())
        .tone(ButtonTone::Banner(role, ink))
        .size(ButtonSize::Large)
        .height(height)
        .children(icon(action).map(Icon::new))
        .label(label.clone())
        .child(probe(id, Kind::Button, label, true, ""))
        .on_click(move |_, _, cx| run(cx))
}

fn icon_button(
    view: &HomeView,
    action: &Action,
    featured: &Featured,
    ink: Hsla,
    height: f32,
    cx: &Context<HomeView>,
) -> IconButton {
    let label = action.label(&view.app.read(cx).translator);
    let id = id_of(action);
    let run = running(view, action, featured);
    IconButton::new(id.clone(), icon(action).unwrap_or(IconName::Plus))
        .look(IconButtonLook::Banner(BannerRole::Other, ink))
        .height(height)
        .tooltip(tooltip(label.clone()))
        .child(probe(id, Kind::Button, label, true, ""))
        .on_click(move |_, _, cx| run(cx))
}

fn details(
    view: &HomeView,
    listed: &ListedArrow,
    ink: Hsla,
    height: f32,
    cx: &Context<HomeView>,
) -> RoundButton {
    let label = view.app.read(cx).t(text::OPEN_DETAILS);
    let page = Route::arrow(bare_namespace(&listed.found.namespace));
    let app = view.app.clone();
    let open = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
        app.update(cx, |model, cx| model.navigate(page.clone(), cx));
    };
    RoundButton::new(
        "home.featured.details",
        IconName::ArrowUpRight,
        label,
        ink,
        height,
        open,
    )
}

fn running(
    view: &HomeView,
    action: &Action,
    featured: &Featured,
) -> impl Fn(&mut gpui::App) + 'static {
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
