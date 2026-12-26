use gpui::prelude::*;
use gpui::{div, Div};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::RowPlaceholder;

const LOADING: &str = "sidebar.skeleton";
const SHARES: [f32; ROWS] = [0.75, 0.5, 2.0 / 3.0, 0.5, 0.6];

pub(super) const ROWS: usize = 5;

pub(super) fn unread() -> Div {
    let rows = SHARES.into_iter().enumerate();
    let rows =
        rows.map(|(index, share)| RowPlaceholder::new(format!("sidebar.unread.{index}"), share));
    div()
        .relative()
        .flex()
        .flex_none()
        .flex_col()
        .children(rows)
        .child(probe(LOADING, Kind::Other, "", true, ""))
}
