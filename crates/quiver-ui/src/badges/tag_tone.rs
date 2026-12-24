use gpui::Hsla;

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TagTone {
    #[default]
    Muted,
    Positive,
    Negative,
}

impl TagTone {
    pub(crate) fn text(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Muted => palette.muted_foreground,
            Self::Positive => palette.positive,
            Self::Negative => palette.negative,
        }
    }
}
