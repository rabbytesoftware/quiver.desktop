use gpui::Hsla;

use crate::style::palette::Palette;

const DIALOG_LINE_OPACITY: f32 = 0.12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputLook {
    #[default]
    Dialog,
    Setting,
    Row,
    RowNumber,
}

impl InputLook {
    pub(crate) fn line(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Dialog => palette.foreground.opacity(DIALOG_LINE_OPACITY),
            Self::Setting | Self::Row | Self::RowNumber => palette.line,
        }
    }

    pub(crate) fn height(self) -> f32 {
        match self {
            Self::Dialog | Self::Setting => 36.0,
            Self::Row | Self::RowNumber => 32.0,
        }
    }

    pub(crate) fn padding(self) -> f32 {
        match self {
            Self::Dialog => 10.0,
            Self::Setting | Self::Row | Self::RowNumber => 12.0,
        }
    }
}
