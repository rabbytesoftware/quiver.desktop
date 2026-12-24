use gpui::Hsla;

use crate::style::palette::Palette;

const DANGER_WASH: f32 = 0.1;
const DANGER_HOVER: f32 = 0.18;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SmallButtonLook {
    #[default]
    Quiet,
    Danger,
}

pub(crate) struct SmallButtonPaint {
    pub(crate) ink: Hsla,
    pub(crate) fill: Option<Hsla>,
    pub(crate) hover: Hsla,
    pub(crate) text: f32,
    pub(crate) weight: f32,
}

impl SmallButtonLook {
    pub(crate) fn paint(
        self,
        palette: &Palette,
    ) -> SmallButtonPaint {
        match self {
            Self::Quiet => SmallButtonPaint {
                ink: palette.sidebar_foreground,
                fill: None,
                hover: palette.sidebar_soft_strong,
                text: 12.0,
                weight: 400.0,
            },
            Self::Danger => SmallButtonPaint {
                ink: palette.destructive,
                fill: Some(palette.destructive.opacity(DANGER_WASH)),
                hover: palette.destructive.opacity(DANGER_HOVER),
                text: 11.0,
                weight: 600.0,
            },
        }
    }
}
