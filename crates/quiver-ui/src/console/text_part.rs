use std::ops::Range;

use gpui::{combine_highlights, HighlightStyle, Hsla, SharedString, StyledText};

use crate::console::text_tone::TextTone;
use crate::style::palette::Palette;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextPart {
    pub text: String,
    pub tone: TextTone,
}

pub(super) fn selection(
    wash: Hsla,
    palette: &Palette,
) -> HighlightStyle {
    HighlightStyle {
        color: Some(palette.foreground),
        background_color: Some(wash),
        ..HighlightStyle::default()
    }
}

pub(super) fn styled(
    parts: &[TextPart],
    selected: Range<usize>,
    palette: &Palette,
    selection: HighlightStyle,
) -> StyledText {
    let text: String = parts.iter().map(|part| part.text.as_str()).collect();
    let highlights = with_the_selection(highlights(parts, palette), selected, selection);
    StyledText::new(text).with_highlights(highlights)
}

fn with_the_selection(
    told_apart: Vec<(Range<usize>, HighlightStyle)>,
    selected: Range<usize>,
    selection: HighlightStyle,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let (from, to) = (selected.start, selected.end);
    let cut = told_apart.into_iter().flat_map(|(at, style)| {
        let starts = from.clamp(at.start, at.end);
        let ends = to.clamp(starts, at.end);
        let inkless = HighlightStyle {
            color: None,
            ..style
        };
        [
            (at.start..starts, style),
            (starts..ends, inkless),
            (ends..at.end, style),
        ]
    });
    let cut = cut.filter(|(part, _)| !part.is_empty());
    combine_highlights(cut, marked(selected, selection)).collect()
}

pub(super) fn plain(
    text: SharedString,
    selected: Range<usize>,
    selection: HighlightStyle,
) -> StyledText {
    StyledText::new(text).with_highlights(marked(selected, selection))
}

fn marked(
    selected: Range<usize>,
    selection: HighlightStyle,
) -> Option<(Range<usize>, HighlightStyle)> {
    (!selected.is_empty()).then_some((selected, selection))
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

    #[test]
    fn selected_text_has_the_ink_of_text_whatever_its_tone() {
        for mode in [Mode::Light, Mode::Dark] {
            let palette = Palette::of(&Tokens::neutral(mode, Backing::Opaque));
            let parts = ["quiet", " also"].map(|text| TextPart {
                text: text.into(),
                tone: TextTone::Quiet,
            });
            let selected = selection(palette.tint, &palette);
            let told_apart = highlights(&parts, &palette);
            let seen = with_the_selection(told_apart, 1..8, selected);
            let quiet = Some(palette.muted_foreground);
            let inks: Vec<_> = seen
                .iter()
                .map(|(at, style)| (at.clone(), style.color))
                .collect();
            let plain = Some(palette.foreground);
            let wanted = [(0..1, quiet), (1..5, plain), (5..8, plain), (8..10, quiet)];
            assert_eq!(inks, wanted, "{mode:?}");
        }
    }
}
