mod button;
mod cards;
mod face;
mod menu;
mod strip;

use gpui::prelude::*;
use gpui::{App, Entity, MouseButton, SharedString};
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{build_tile, heading, TileInput, TileKind};
use quiver_ui::Tile;

use crate::model::{AppModel, Route};
use crate::views::carried_arrow::CarriedArrow;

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
    let (opens, page) = (app.clone(), page_of(&card));
    let tile = tile.on_click(move |_, _, cx| {
        let page = page.clone();
        opens.update(cx, |model, cx| model.navigate(page, cx));
    });
    match card.kind {
        TileKind::Arrow => handled(tile, card, app, cx),
        TileKind::Collection => tile,
    }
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
    services
        .downloads
        .read(&host, |downloads| card.with_downloads(downloads))
}

pub fn page_of(card: &TileInput) -> Route {
    match card.kind {
        TileKind::Arrow => Route::arrow(card.opens.clone()),
        TileKind::Collection => Route::Collection {
            id: card.opens.clone(),
        },
    }
}

pub fn tile_id(
    screen: &str,
    namespace: &str,
) -> String {
    format!("{screen}.tile.{namespace}")
}

fn face_of(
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
    Tile::new(named, card.namespace.clone(), width, face::art(&shown))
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
    with_menu(tile, card, app)
}

pub fn with_menu(
    tile: Tile,
    card: TileInput,
    app: &Entity<AppModel>,
) -> Tile {
    let app = app.clone();
    tile.on_mouse_down(MouseButton::Right, move |_, window, cx| {
        menu::open(&card, &app, window, cx);
    })
}

#[cfg(test)]
mod tests;
