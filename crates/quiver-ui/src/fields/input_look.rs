use gpui::Hsla;

use crate::style::palette::Palette;

const DIALOG_LINE_OPACITY: f32 = 0.12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputLook {
    #[default]
    Dialog,
    Setting,
}

impl InputLook {
    pub(crate) fn line(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Dialog => palette.foreground.opacity(DIALOG_LINE_OPACITY),
            Self::Setting => palette.line,
        }
    }

    pub(crate) fn padding(self) -> f32 {
        match self {
            Self::Dialog => 10.0,
            Self::Setting => 12.0,
        }
    }
}
