use gpui::prelude::*;
use gpui::{div, px, App, FontWeight, Hsla, SharedString, Window};
use quiver_theme::FontFamily;

use crate::text::tracked_text::TrackedText;

const TEXT: f32 = 9.5;
const LINE: f32 = 16.0;
const TRACKING: f32 = 0.06;
const RADIUS: f32 = 4.0;
const ON_THE_BASELINE: f32 = 2.0;

#[derive(IntoElement)]
pub(super) struct LevelChip {
    pub word: SharedString,
    pub wash: Hsla,
    pub ink: Hsla,
}

impl RenderOnce for LevelChip {
    fn render(
        self,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let word = TrackedText::new(self.word, TEXT, LINE, TRACKING * TEXT, self.ink)
            .weight(FontWeight::SEMIBOLD)
            .family(FontFamily::Mono.family());
        div()
            .w_full()
            .h(px(LINE))
            .mt(px(ON_THE_BASELINE))
            .flex()
            .justify_center()
            .rounded(px(RADIUS))
            .bg(self.wash)
            .child(word)
    }
}
