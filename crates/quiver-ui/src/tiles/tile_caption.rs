use gpui::prelude::*;
use gpui::{div, px, App, ElementId, FontWeight, Window};

use crate::style::active_quiver::ActiveQuiver;
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::tabular::Tabular;
use crate::text::tracked_text::TrackedText;
use crate::tiles::caption_words::CaptionWords;

const TOP: f32 = 9.0;
const TEXT: f32 = 12.0;
const LINE: f32 = 1.35 * TEXT;
const LINES: usize = 2;
const HEIGHT: f32 = 32.0;
const GAP: f32 = 3.0;

#[derive(IntoElement)]
pub(crate) struct TileCaption {
    pub id: ElementId,
    pub width: f32,
    pub words: CaptionWords,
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
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let words = self.words;
        let heading = words.heading.map(|heading| {
            TrackedText::new(heading, TEXT, LINE, 0.0, palette.foreground)
                .weight(FontWeight::SEMIBOLD)
        });
        let text = TrackedText::new(
            words.text.clone(),
            TEXT,
            LINE,
            0.0,
            palette.muted_foreground,
        )
        .max_lines(LINES);
        let has_more = words.is_whole_in_a_tooltip && text.is_cut_at(self.width, window);
        let selector = self.id.to_string();
        let text = div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .flex()
            .when(has_more, |shown| shown.tip(tooltip(words.text)))
            .child(text);
        div()
            .mt(px(TOP))
            .min_h(px(HEIGHT))
            .flex()
            .flex_col()
            .gap(px(GAP))
            .tabular_numbers()
            .children(heading)
            .child(text)
    }
}
