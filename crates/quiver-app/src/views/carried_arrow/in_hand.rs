use gpui::prelude::*;
use gpui::{div, px, Div, Pixels, Point};
use quiver_ui::{RowLook, TreeRow};

const HELD_AT_X: f32 = 24.0;
const HELD_AT_Y: f32 = 18.0;

pub fn in_hand(
    row: TreeRow,
    grabbed_at: Point<Pixels>,
) -> Div {
    div()
        .relative()
        .left(grabbed_at.x - px(HELD_AT_X))
        .top(grabbed_at.y - px(HELD_AT_Y))
        .child(row.look(RowLook::Carried))
}
