use std::ops::Range;

use gpui::{combine_highlights, HighlightStyle, Hsla, SharedString, StyledText};

use crate::console::text_tone::TextTone;
use crate::style::palette::Palette;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextPart {
    pub text: String,
    pub tone: TextTone,
}

pub(super) fn styled(
    parts: &[TextPart],
    selected: Range<usize>,
    palette: &Palette,
    selection: Hsla,
) -> StyledText {
    let text: String = parts.iter().map(|part| part.text.as_str()).collect();
    let told_apart = highlights(parts, palette);
    let marked = marked(selected, selection);
    StyledText::new(text).with_highlights(combine_highlights(told_apart, marked))
}

pub(super) fn plain(
    text: SharedString,
    selected: Range<usize>,
    selection: Hsla,
) -> StyledText {
    StyledText::new(text).with_highlights(marked(selected, selection))
}

fn marked(
    selected: Range<usize>,
    selection: Hsla,
) -> Option<(Range<usize>, HighlightStyle)> {
    let style = HighlightStyle {
        background_color: Some(selection),
        ..HighlightStyle::default()
    };
    (!selected.is_empty()).then_some((selected, style))
}

fn highlights(
    parts: &[TextPart],
    palette: &Palette,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut at = 0;
    let mut told_apart = Vec::new();
    for part in parts {
        let ends = at + part.text.len();
        if let Some(style) = part.tone.style(palette) {
            told_apart.push((at..ends, style));
        }
        at = ends;
    }
    told_apart
}

#[cfg(test)]
mod tests {
    use gpui::FontWeight;
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    #[test]
    fn each_part_is_told_apart_where_it_stands() {
        let palette = Palette::of(&Tokens::neutral(Mode::Light, Backing::Opaque));
        let part = |text: &str, tone| TextPart {
            text: text.into(),
            tone,
        };
        let parts = [
            part("é ", TextTone::Plain),
            part("k=", TextTone::Quiet),
            part("v", TextTone::Value),
            part("doom", TextTone::Arrow),
        ];
        let seen: Vec<_> = highlights(&parts, &palette)
            .into_iter()
            .map(|(range, style)| (range, style.color, style.font_weight))
            .collect();
        assert_eq!(
            seen,
            [
                (3..5, Some(palette.muted_foreground), None),
                (5..6, Some(palette.foreground), Some(FontWeight::MEDIUM)),
                (6..10, Some(palette.tint), Some(FontWeight::SEMIBOLD)),
            ]
        );
    }
}
