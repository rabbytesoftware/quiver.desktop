use std::ops::Range;

use gpui::{HighlightStyle, StyledText};

use crate::console::text_tone::TextTone;
use crate::style::palette::Palette;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextPart {
    pub text: String,
    pub tone: TextTone,
}

pub(super) fn styled(
    parts: &[TextPart],
    palette: &Palette,
) -> StyledText {
    let text: String = parts.iter().map(|part| part.text.as_str()).collect();
    StyledText::new(text).with_highlights(highlights(parts, palette))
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
