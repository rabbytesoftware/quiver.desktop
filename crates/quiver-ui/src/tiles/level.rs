use gpui::Hsla;

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Low,
    Medium,
    High,
}

impl Level {
    pub(crate) const STEPS: usize = 3;

    pub(crate) fn filled(self) -> usize {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }

    pub(crate) fn color(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Low => palette.level_low,
            Self::Medium => palette.level_medium,
            Self::High => palette.level_high,
        }
    }
}
