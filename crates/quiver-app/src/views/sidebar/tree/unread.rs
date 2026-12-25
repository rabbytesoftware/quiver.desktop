use gpui::prelude::*;
use gpui::{div, px, relative, Div};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Skeleton, TreeRow};

const LOADING: &str = "sidebar.skeleton";
const SHARES: [f32; 5] = [0.75, 0.5, 2.0 / 3.0, 0.5, 0.6];
const BAR: f32 = 20.0;
const GAP: f32 = 8.0;
const PADDING: f32 = 12.0;

pub(super) const ROWS: usize = 4;

pub(super) fn unread() -> Div {
    let bars = SHARES.into_iter().enumerate().map(|(index, share)| {
        Skeleton::new(relative(share), px(BAR))
            .debug_selector(move || format!("sidebar.unread.{index}"))
    });
    div()
        .relative()
        .flex()
        .flex_none()
        .flex_col()
        .gap(px(GAP))
        .p(px(PADDING))
        .h(px(ROWS as f32 * TreeRow::PITCH))
        .children(bars)
        .child(probe(LOADING, Kind::Other, "", true, ""))
}
