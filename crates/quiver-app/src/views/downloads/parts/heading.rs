use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight};
use quiver_theme::FontFamily;
use quiver_ui::{ActiveQuiver, Button, TrackedText};

const TEXT: f32 = 20.0;
const LINE: f32 = 1.2 * TEXT;
const TRACKING: f32 = -0.03 * TEXT;
const ABOVE: f32 = 32.0;
const BELOW: f32 = 12.0;

pub(super) fn heading(
    words: String,
    action: Option<Button>,
    cx: &App,
) -> Div {
    let ink = cx.quiver().palette.foreground;
    let selector = format!("downloads.heading.{words}");
    let words = TrackedText::new(words, TEXT, LINE, TRACKING, ink)
        .weight(FontWeight::SEMIBOLD)
        .family(FontFamily::Display.family());
    div()
        .flex()
        .items_center()
        .justify_between()
        .mt(px(ABOVE))
        .mb(px(BELOW))
        .child(div().debug_selector(move || selector).child(words))
        .children(action)
}
