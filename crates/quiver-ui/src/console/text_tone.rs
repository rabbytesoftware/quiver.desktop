use gpui::{FontWeight, HighlightStyle};

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextTone {
    Plain,
    Quiet,
    Value,
    Arrow,
}

impl TextTone {
    pub(super) fn style(
        self,
        palette: &Palette,
    ) -> Option<HighlightStyle> {
        let (colour, weight) = match self {
            Self::Plain => return None,
            Self::Quiet => (palette.muted_foreground, None),
            Self::Value => (palette.foreground, Some(FontWeight::MEDIUM)),
            Self::Arrow => (palette.tint, Some(FontWeight::SEMIBOLD)),
        };
        Some(HighlightStyle {
            color: Some(colour),
            font_weight: weight,
            ..HighlightStyle::default()
        })
    }
}
