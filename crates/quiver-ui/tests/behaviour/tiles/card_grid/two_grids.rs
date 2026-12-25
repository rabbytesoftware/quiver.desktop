use gpui::prelude::*;
use gpui::{div, px, App, Context, ElementId, SharedString, Window};
use quiver_ui::{Button, CardGrid, ScrollArea, Tile, TileArt};

use super::COLUMNS;

pub struct TwoGrids(pub [usize; 2]);

pub fn id_in(
    grid: usize,
    card: usize,
) -> SharedString {
    format!("grid-{grid}-{card}").into()
}

fn grid(
    number: usize,
    count: usize,
) -> CardGrid {
    let height = |_, width, _: &mut Window, _: &mut App| Tile::height(width);
    let grid = CardGrid::new(count, COLUMNS, height, move |card, width, _, _| {
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        Tile::new(id_in(number, card), "doom", width, art).into_any_element()
    });
    grid.recognising(move |holder, card| *holder == ElementId::from(id_in(number, card)))
}

impl Render for TwoGrids {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let [first, second] = self.0;
        let area = ScrollArea::new("area")
            .child(Button::new("before"))
            .child(grid(0, first))
            .child(grid(1, second))
            .child(Button::new("after"));
        div().w(px(1000.0)).h(px(600.0)).child(area)
    }
}
