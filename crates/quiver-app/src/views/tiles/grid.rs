use std::rc::Rc;

use gpui::{App, Entity, IntoElement, Window};
use quiver_state::tile::{columns_that_fit, TileInput};
use quiver_ui::{CardGrid, Tile};

use super::tile;
use crate::model::AppModel;
use crate::views::grid_page::content_width;

pub fn card_grid(
    screen: &'static str,
    cards: Vec<TileInput>,
    columns: usize,
    app: &Entity<AppModel>,
    window: &Window,
    cx: &App,
) -> CardGrid {
    let columns = columns_that_fit(columns, content_width(app.read(cx), window));
    card_grid_of(screen, cards, columns, app)
}

pub fn card_grid_of(
    screen: &'static str,
    cards: Vec<TileInput>,
    columns: usize,
    app: &Entity<AppModel>,
) -> CardGrid {
    let has_heading = cards.iter().any(|card| card.page_of.is_some());
    let (cards, app): (Rc<[TileInput]>, _) = (cards.into(), app.clone());
    CardGrid::new(
        cards.len(),
        columns,
        move |width| Tile::height(width, has_heading),
        move |index, width, _, cx| tile(screen, &cards[index], width, &app, cx).into_any_element(),
    )
}
