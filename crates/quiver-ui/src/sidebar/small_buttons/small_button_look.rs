use gpui::transparent_black;

use crate::sidebar::small_buttons::small_button_paint::SmallButtonPaint;
use crate::style::palette::Palette;

const DANGER_WASH: f32 = 0.1;
const DANGER_HOVER: f32 = 0.18;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SmallButtonLook {
    #[default]
    Quiet,
    Danger,
}

impl SmallButtonLook {
    pub(crate) fn paint(
        self,
        palette: &Palette,
    ) -> SmallButtonPaint {
        match self {
            Self::Quiet => SmallButtonPaint {
                ink: palette.sidebar_foreground,
                fill: transparent_black(),
                hover: palette.on_glass(palette.sidebar_soft_strong),
                text: 12.0,
                weight: 400.0,
            },
            Self::Danger => SmallButtonPaint {
                ink: palette.destructive,
                fill: palette.destructive.opacity(DANGER_WASH),
                hover: palette.destructive.opacity(DANGER_HOVER),
                text: 11.0,
                weight: 600.0,
            },
        }
    }
}
