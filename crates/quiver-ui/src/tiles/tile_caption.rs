use gpui::prelude::*;
use gpui::{black, div, px, App, ElementId, FontWeight, Hsla, SharedString, Window};

use quiver_theme::FontFamily;

use crate::style::active_quiver::ActiveQuiver;
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::tracked_text::TrackedText;
use crate::tiles::caption_words::CaptionWords;

pub(super) const TOP: f32 = 9.0;
const TEXT: f32 = 12.0;
pub(super) const LINE: f32 = 1.35 * TEXT;
const LINES: usize = 2;
const LEAST_WORDS: f32 = 32.0;
pub(super) const GAP: f32 = 3.0;

#[derive(IntoElement)]
pub(crate) struct TileCaption {
    pub id: ElementId,
    pub width: f32,
    pub words: CaptionWords,
}

impl TileCaption {
    pub(crate) const HEIGHT: f32 = TOP + LINE * LINES as f32;

    pub(crate) fn measured(
        words: &CaptionWords,
        width: f32,
        window: &Window,
    ) -> f32 {
        let rows = lines(words.text.clone(), black()).rows_at(width, window);
        let text = LINE * rows as f32;
        let whole = match words.heading {
            Some(_) => LINE + GAP + text,
            None => text,
        };
        TOP + whole.max(LEAST_WORDS)
    }
}

fn line(
    text: SharedString,
    ink: Hsla,
) -> TrackedText {
    TrackedText::new(text, TEXT, LINE, 0.0, ink)
        .family(FontFamily::Sans.family())
        .tabular()
}

fn lines(
    text: SharedString,
    ink: Hsla,
) -> TrackedText {
    line(text, ink).max_lines(LINES)
}

impl RenderOnce for TileCaption {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let words = self.words;
        let heading = words
            .heading
            .map(|heading| line(heading, palette.foreground).weight(FontWeight::SEMIBOLD));
        let whole = lines(words.text.clone(), palette.muted_foreground);
        let has_more = words.is_whole_in_a_tooltip && whole.is_cut_at(self.width, window);
        let text = div()
            .child(lines(words.text.clone(), palette.muted_foreground))
            .debug_selector({
                let text = words.text.clone();
                move || text.to_string()
            });
        let selector = self.id.to_string();
        let text = div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .when(has_more, |shown| shown.tip(tooltip(words.text)))
            .child(text);
        div()
            .mt(px(TOP))
            .min_h(px(LEAST_WORDS))
            .flex()
            .flex_col()
            .gap(px(GAP))
            .children(heading)
            .child(text)
    }
}
