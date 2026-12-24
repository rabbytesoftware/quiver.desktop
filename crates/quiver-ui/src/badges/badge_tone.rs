use gpui::Hsla;

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeTone {
    #[default]
    Plain,
    Attention,
}

impl BadgeTone {
    pub(crate) fn text(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Plain => palette.foreground,
            Self::Attention => palette.attention,
        }
    }
}
