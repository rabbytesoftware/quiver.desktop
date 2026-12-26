use gpui::{App, FontWeight};
use quiver_theme::FontFamily;
use quiver_ui::{ActiveQuiver, TrackedText};

const TEXT: f32 = 10.0;
const LINE: f32 = 13.0;
const FIELD_LINE: f32 = 12.0;
const TRACKING: f32 = 0.09 * TEXT;

pub fn caption(
    words: &str,
    cx: &App,
) -> TrackedText {
    caption_in_line(words, LINE, cx)
}

pub fn field_caption(
    words: &str,
    cx: &App,
) -> TrackedText {
    caption_in_line(words, FIELD_LINE, cx)
}

pub fn caption_in_line(
    words: &str,
    line: f32,
    cx: &App,
) -> TrackedText {
    let ink = cx.quiver().palette.muted_foreground;
    TrackedText::new(words.to_uppercase(), TEXT, line, TRACKING, ink)
        .weight(FontWeight::MEDIUM)
        .family(FontFamily::Mono.family())
}
