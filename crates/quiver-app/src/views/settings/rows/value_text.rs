use gpui::prelude::*;
use gpui::{div, px, App, Div, SharedString};
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{words, ActiveQuiver};

const TEXT: f32 = 12.5;

pub fn value_text(
    id: impl Into<SharedString>,
    value: impl Into<SharedString>,
    cx: &App,
) -> Div {
    let value = value.into();
    div()
        .relative()
        .font_family(FontFamily::Mono.family())
        .text_size(px(TEXT))
        .text_color(cx.quiver().palette.muted_foreground)
        .child(words(value.clone()))
        .child(probe(id.into(), Kind::Text, value, true, ""))
}
