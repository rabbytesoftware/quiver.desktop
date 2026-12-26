use gpui::prelude::*;
use gpui::{black, div, px, App, ElementId, FontWeight, Hsla, SharedString, Window};

use quiver_theme::FontFamily;

use crate::style::active_quiver::ActiveQuiver;
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::tracked_text::TrackedText;
use crate::tiles::caption_words::CaptionWords;

const ELLIPSIS: &str = "…";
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

fn cut_before(
    end: &str,
    text: &str,
    fits: impl Fn(&str) -> bool,
) -> Option<SharedString> {
    let begun = text.strip_suffix(end)?;
    let cut_at = |(at, _): (usize, char)| format!("{}{ELLIPSIS}{end}", begun[..at].trim_end());
    let cuts: Vec<String> = begun.char_indices().map(cut_at).collect();
    let fitting = cuts.partition_point(|cut| fits(cut));
    let longest = fitting.checked_sub(1)?;
    cuts.into_iter().nth(longest).map(Into::into)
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
        let is_cut = |text: &TrackedText| text.is_cut_at(self.width, window);
        let has_more = words.is_whole_in_a_tooltip && is_cut(&whole);
        let shorter = words.kept_end.filter(|_| is_cut(&whole)).and_then(|end| {
            cut_before(&end, &words.text, |text| {
                !is_cut(&lines(text.to_owned().into(), palette.muted_foreground))
            })
        });
        let painted = shorter.unwrap_or_else(|| words.text.clone());
        let text = div()
            .child(lines(painted.clone(), palette.muted_foreground))
            .debug_selector(move || painted.to_string());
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

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    const END: &str = " to close";
    const NARROW: f32 = 190.0;

    #[gpui::test]
    fn a_sentence_too_long_for_its_lines_is_cut_before_its_end(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        let name = "An App With Quite A Long Name ".repeat(6);
        let sentence = format!("Waiting for {name}{END}");
        cx.update(|window, _| {
            let is_cut = |text: &str| {
                let text = lines(text.to_owned().into(), black());
                text.is_cut_at(NARROW, window)
            };
            assert!(is_cut(&sentence));
            let shown = cut_before(END, &sentence, |text| !is_cut(text)).unwrap();
            assert!(!is_cut(&shown), "{shown}");
            let begun = shown.strip_suffix(&format!("{ELLIPSIS}{END}")).unwrap();
            assert!(sentence.starts_with(begun), "{shown}");
            let with_more = sentence.chars().take(begun.chars().count() + 3);
            let with_more: String = with_more.collect();
            assert!(is_cut(&format!("{with_more}{ELLIPSIS}{END}")), "{shown}");
        });
    }
}
