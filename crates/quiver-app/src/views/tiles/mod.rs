mod button;
mod face;
mod grid;
mod menu;
mod strip;

use gpui::prelude::*;
use gpui::{App, Entity, MouseButton, SharedString};
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{build_tile, heading, TileInput, TileKind};
use quiver_ui::Tile;

use crate::model::{AppModel, Route};
use crate::views::carried_arrow::CarriedArrow;

pub use face::{art, icon_of};
pub use grid::{card_grid, card_grid_of};
pub use strip::strip;

pub fn tile(
    screen: &str,
    card: &TileInput,
    width: f32,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let (host, platform) = {
        let host = &app.read(cx).services.host;
        (host.id(), host.platform())
    };
    let card = TileInput {
        host_platform: platform,
        ..card.clone()
    };
    let model = build_tile(&card);
    let page = bare_namespace(&card.namespace).to_owned();
    let id = format!("{screen}.tile.{}", card.namespace);
    let art = face::art(&model);
    let carried = CarriedArrow::of_card(&host, &card, art.arrow_icon());
    let to = match card.kind {
        TileKind::Arrow => Route::arrow(page.clone()),
        TileKind::Collection => Route::Collection {
            id: card.namespace.clone(),
        },
    };
    let opens = app.clone();
    let tile = Tile::new(
        SharedString::from(id.clone()),
        card.namespace.clone(),
        width,
        art,
    )
    .strip(strip(&id, &model, app, cx))
    .badge(face::badge(&model, &page, app.read(cx)))
    .actions(button::button(&model, &card, &page, app, cx))
    .heading(heading(&card, &app.read(cx).translator).map(Into::into))
    .caption(model.caption.clone())
    .dragged(CarriedArrow::is_lifted(&host, &card.namespace, cx))
    .probe(format!("{screen}.tile.{page}"), card.name.clone())
    .on_click(move |_, _, cx| {
        let route = to.clone();
        opens.update(cx, |model, cx| model.navigate(route, cx));
    });
    if card.kind == TileKind::Collection {
        return tile;
    }
    let app = app.clone();
    tile.when_some(carried, |tile, carried| {
        tile.on_drag(carried, CarriedArrow::lift)
    })
    .on_mouse_down(MouseButton::Right, move |_, window, cx| {
        menu::open(&card, &app, window, cx);
    })
}

#[cfg(test)]
mod tests;
