use gpui::prelude::*;
use gpui::{div, px, App, FontWeight, SharedString, Window};

use crate::style::active_quiver::ActiveQuiver;
use crate::text::tabular::Tabular;
use crate::text::tracked_text::TrackedText;

const TOP: f32 = 9.0;
const TEXT: f32 = 12.0;
const LINE: f32 = 1.35 * TEXT;
const LINES: usize = 2;
const HEIGHT: f32 = 32.0;
const GAP: f32 = 3.0;

#[derive(Default, IntoElement)]
pub(crate) struct TileCaption {
    pub heading: Option<SharedString>,
    pub text: SharedString,
}

impl TileCaption {
    pub(crate) fn height(has_heading: bool) -> f32 {
        let text = LINE * LINES as f32;
        match has_heading {
            true => TOP + LINE + GAP + text,
            false => TOP + text,
        }
    }
}

impl RenderOnce for TileCaption {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let heading = self.heading.map(|heading| {
            TrackedText::new(heading, TEXT, LINE, 0.0, palette.foreground)
                .weight(FontWeight::SEMIBOLD)
        });
        let text = TrackedText::new(self.text, TEXT, LINE, 0.0, palette.muted_foreground);
        div()
            .mt(px(TOP))
            .min_h(px(HEIGHT))
            .flex()
            .flex_col()
            .gap(px(GAP))
            .tabular_numbers()
            .children(heading)
            .child(text.max_lines(LINES))
    }
}
