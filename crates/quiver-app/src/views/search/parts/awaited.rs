use gpui::prelude::*;
use gpui::{div, px, relative, Div};
use quiver_ui::{FilterRow, Skeleton};

const COUNT_WIDTH: f32 = 72.0;
const BAR: f32 = 12.0;
const ROW_SHARES: [f32; 3] = [0.7, 0.5, 0.6];

pub(super) fn count() -> Skeleton {
    Skeleton::new(px(COUNT_WIDTH), px(BAR)).debug_selector(|| "search.count.awaited".into())
}

pub(super) fn rows() -> Div {
    let bars = ROW_SHARES.map(|share| {
        let row = div()
            .flex()
            .items_center()
            .h(px(FilterRow::HEIGHT))
            .px(px(FilterRow::PADDING));
        row.child(Skeleton::new(relative(share), px(BAR)))
    });
    div()
        .debug_selector(|| "search.rows.awaited".into())
        .children(bars)
}
