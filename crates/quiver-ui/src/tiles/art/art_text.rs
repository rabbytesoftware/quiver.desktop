use gpui::{white, FontWeight, Hsla, SharedString};
use quiver_theme::FontFamily;

use crate::text::tracked_text::TrackedText;

const OWNER_TEXT: f32 = 10.0;
const OWNER_TRACKING: f32 = 0.1 * OWNER_TEXT;
const OWNER_OPACITY: f32 = 0.8;
const SOURCE_TEXT: f32 = 10.0;
const SOURCE_LINE: f32 = 1.35 * SOURCE_TEXT;
const TITLE_TRACKING: f32 = -0.04;
const TITLE_LINE: f32 = 1.2;

pub(crate) fn title(
    text: SharedString,
    size: f32,
) -> TrackedText {
    let tracking = TITLE_TRACKING * size;
    display(text, size, TITLE_LINE * size, tracking, white()).weight(FontWeight::SEMIBOLD)
}

pub(crate) fn letter(
    text: SharedString,
    size: f32,
    tracking: f32,
    color: Hsla,
) -> TrackedText {
    display(text, size, size, tracking * size, color).weight(FontWeight::BOLD)
}

pub(crate) fn owner(text: &SharedString) -> TrackedText {
    let ink = white().opacity(OWNER_OPACITY);
    TrackedText::new(
        text.to_uppercase(),
        OWNER_TEXT,
        OWNER_TEXT,
        OWNER_TRACKING,
        ink,
    )
    .weight(FontWeight::MEDIUM)
    .family(FontFamily::Mono.family())
}

pub(crate) fn source(text: SharedString) -> TrackedText {
    TrackedText::new(text, SOURCE_TEXT, SOURCE_LINE, 0.0, white())
        .weight(FontWeight::MEDIUM)
        .family(FontFamily::Mono.family())
        .wrap()
}

fn display(
    text: SharedString,
    size: f32,
    line: f32,
    tracking: f32,
    color: Hsla,
) -> TrackedText {
    TrackedText::new(text, size, line, tracking, color).family(FontFamily::Display.family())
}
