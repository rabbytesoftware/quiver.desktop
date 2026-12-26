use gpui::prelude::*;
use gpui::{div, App, FontWeight, SharedString, Window};
use quiver_theme::FontFamily;

use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const TEXT: f32 = 20.0;
const LINE: f32 = 1.2 * TEXT;
const TRACKING: f32 = -0.03 * TEXT;

#[derive(IntoElement)]
pub struct DialogTitle {
    text: SharedString,
}

impl DialogTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for DialogTitle {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let color = cx.quiver().palette.foreground;
        let title = TrackedText::new(self.text, TEXT, LINE, TRACKING, color)
            .family(FontFamily::Display.family())
            .weight(FontWeight::SEMIBOLD);
        div()
            .debug_selector(|| "dialog-title".into())
            .min_w_0()
            .child(title)
    }
}
