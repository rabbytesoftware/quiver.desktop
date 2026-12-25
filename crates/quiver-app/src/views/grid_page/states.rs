use gpui::prelude::*;
use gpui::{div, px, Div, FontWeight, SharedString};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Button;

const NOTICE_AROUND: f32 = 90.0;
const NOTICE_GAP: f32 = 10.0;
const NOTICE_TEXT: f32 = 18.0;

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
        .items_start()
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
