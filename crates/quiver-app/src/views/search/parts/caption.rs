use gpui::{App, FontWeight};
use quiver_theme::FontFamily;
use quiver_ui::{ActiveQuiver, TrackedText};

const TEXT: f32 = 10.0;
const LINE: f32 = 14.0;
const TRACKING: f32 = 0.09 * TEXT;

pub(super) fn caption(
    words: &str,
    cx: &App,
) -> TrackedText {
    let ink = cx.quiver().palette.muted_foreground;
    TrackedText::new(words.to_uppercase(), TEXT, LINE, TRACKING, ink)
        .weight(FontWeight::MEDIUM)
        .family(FontFamily::Mono.family())
}
