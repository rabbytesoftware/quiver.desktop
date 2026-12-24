use gpui::prelude::*;
use gpui::{div, px, Div, FontWeight, SharedString};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Button, CardGrid, Tile};

const NOTICE_AROUND: f32 = 96.0;
const NOTICE_GAP: f32 = 16.0;
const NOTICE_TEXT: f32 = 18.0;
const CAPTION_ABOVE: f32 = 10.0;
const CAPTION_LINE: f32 = 12.0;
const CAPTION_SHARE: f32 = 0.7;

pub fn notice(
    id: impl Into<SharedString>,
    words: String,
    action: Option<Button>,
) -> Div {
    let id: SharedString = id.into();
    let reported = probe(id, Kind::Other, words.clone(), true, "");
    div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(NOTICE_GAP))
        .py(px(NOTICE_AROUND))
        .child(
            div()
                .text_size(px(NOTICE_TEXT))
                .font_weight(FontWeight::SEMIBOLD)
                .child(words),
        )
        .children(action)
        .child(reported)
}

pub fn placeholders(
    screen: &str,
    count: usize,
    columns: usize,
) -> Div {
    let height = |width| Tile::height(width, false);
    let grid = CardGrid::new(
        SharedString::from(format!("{screen}.placeholders")),
        count,
        columns,
        height,
        |_, width, _, cx| {
            let soft = cx.quiver().palette.soft_strong;
            let caption = div()
                .h(px(CAPTION_LINE))
                .w(px(width * CAPTION_SHARE))
                .bg(soft);
            div()
                .child(div().h(px(width / 2.0)).bg(soft))
                .child(caption.mt(px(CAPTION_ABOVE)))
                .into_any_element()
        },
    );
    let id = format!("{screen}.skeleton");
    div()
        .relative()
        .child(grid)
        .child(probe(id, Kind::Other, "", true, ""))
}
