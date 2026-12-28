mod button;
mod cards;
mod face;
mod menu;
mod strip;

use gpui::prelude::*;
use gpui::{App, Entity, SharedString};
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{build_tile, heading, TileInput, TileKind};
use quiver_ui::{ArtLook, Tile};

use crate::model::{AppModel, OpenedCard, Route};
use crate::views::carried_arrow::CarriedArrow;
use crate::views::hosted::hosted;
use crate::views::menus::AsksForMenu;

pub use cards::Cards;
pub use face::{art, icon_of, system};
pub use strip::strip;

pub fn tile(
    screen: &str,
    card: TileInput,
    width: f32,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let card = as_it_stands(card, app, cx);
    let tile = face_of(screen, &card, width, app, cx);
    match card.kind {
        TileKind::Arrow => handled(tile, screen, card, app, cx),
        TileKind::Collection => leading_to_its_page(tile, &card, app),
    }
}

fn leading_to_its_page(
    tile: Tile,
    card: &TileInput,
    app: &Entity<AppModel>,
) -> Tile {
    let (opens, id) = (app.clone(), card.opens.clone());
    tile.on_click(move |_, _, cx| {
        let page = Route::Collection { id: id.clone() };
        opens.update(cx, |model, cx| model.navigate(page, cx));
    })
}

pub fn as_it_stands(
    card: TileInput,
    app: &Entity<AppModel>,
    cx: &App,
) -> TileInput {
    let services = &app.read(cx).services;
    let host = services.host.id();
    let card = TileInput {
        host_platform: services.host.platform(),
        ..card
    };
    let name_of = |namespace: &str| services.arrows.name_of(namespace);
    services
        .downloads
        .read(&host, |downloads| card.with_downloads(downloads, name_of))
}

pub fn opened(
    host: &str,
    card: &TileInput,
    place: impl Into<SharedString>,
    look: ArtLook,
) -> OpenedCard {
    OpenedCard {
        host: host.into(),
        opens: card.opens.clone(),
        place: place.into(),
        look,
        art: face::art(&build_tile(card)),
        address: card.namespace.clone(),
        description: card.description.clone(),
        banner: card.banner.clone(),
        icon: card.icon.clone(),
    }
}

pub fn tile_id(
    screen: &str,
    namespace: &str,
) -> String {
    format!("{screen}.tile.{namespace}")
}

pub fn face_of(
    screen: &str,
    card: &TileInput,
    width: f32,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let shown = build_tile(card);
    let model = app.read(cx);
    let page = bare_namespace(&card.namespace);
    let id = tile_id(screen, &card.namespace);
    let host = model.services.host.id();
    let downloaded = model.services.downloads.arrow_share(&host, &card.namespace);
    let named = SharedString::from(id.clone());
    Tile::new(named, hosted(&card.namespace), width, face::art(&shown))
        .strip(strip::strip(&id, &shown, app, cx))
        .badge(face::badge(&shown, page, model))
        .actions(button::button(&shown, card, app, cx))
        .progress(card.progress(downloaded))
        .heading(heading(card, &model.translator).map(Into::into))
        .caption(shown.caption)
        .probe(format!("{screen}.tile.{page}"), card.name.clone())
}

fn handled(
    tile: Tile,
    screen: &str,
    card: TileInput,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let host = app.read(cx).services.host.id();
    let carried = card.can_be_carried().then(|| {
        let icon = face::icon_of(&card);
        CarriedArrow::new(&host, &card.namespace, card.name.clone(), icon)
    });
    let tile = tile
        .dragged(CarriedArrow::is_lifted(&host, &card.namespace, cx))
        .when_some(carried, |tile, carried| {
            tile.on_drag(carried, CarriedArrow::lift)
        });
    let place = format!("{screen}.tile.{}", card.opens);
    opening(tile, card, place, app, cx)
}

pub fn opening(
    tile: Tile,
    card: TileInput,
    place: impl Into<SharedString>,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let model = app.read(cx);
    let host = model.services.host.id();
    let opened = opened(&host, &card, place, ArtLook::Card);
    let perch = model.perch_of(&opened);
    let (opens, pressed) = (app.clone(), opened.clone());
    let tile = tile.perch(perch).on_click(move |_, _, cx| {
        let pressed = pressed.clone();
        opens.update(cx, |model, cx| model.open_card(pressed, cx));
    });
    let app = app.clone();
    tile.on_menu(move |place, window, cx| {
        menu::open(&card, &opened, &app, place, window, cx);
    })
}

#[cfg(test)]
mod tests;
