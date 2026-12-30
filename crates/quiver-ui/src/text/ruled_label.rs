use gpui::prelude::*;
use gpui::{div, px, App, FontWeight, SharedString, Window};
use quiver_theme::FontFamily;

use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const GAP: f32 = 12.0;
const TEXT: f32 = 10.0;
const LINE: f32 = 12.0;
const TRACKING: f32 = 0.09 * TEXT;

#[derive(IntoElement)]
pub struct RuledLabel(SharedString);

impl RuledLabel {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}

impl RenderOnce for RuledLabel {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let ink = palette.muted_foreground;
        let label = TrackedText::new(self.0.to_uppercase(), TEXT, LINE, TRACKING, ink)
            .weight(FontWeight::MEDIUM)
            .family(FontFamily::Mono.family());
        div()
            .flex()
            .items_center()
            .gap(px(GAP))
            .child(div().flex_none().child(label))
            .child(div().flex_1().h(px(1.0)).bg(palette.line))
    }
}
