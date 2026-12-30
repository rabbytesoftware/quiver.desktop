use gpui::{transparent_black, Hsla};

use crate::buttons::face::Face;
use crate::style::palette::Palette;

const HOVER_BRIGHTNESS: f32 = 0.94;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ButtonLook {
    pub rest: Face,
    pub hover: Face,
    pub ring: Hsla,
}

impl ButtonLook {
    pub(crate) fn on_page(
        palette: &Palette,
        text: Hsla,
        line: Hsla,
    ) -> Self {
        let rest = Face {
            background: transparent_black(),
            text,
            line,
        };
        Self {
            rest,
            hover: Face {
                background: palette.soft,
                ..rest
            },
            ring: palette.tint,
        }
    }

    pub(crate) fn on_banner(
        rest: Face,
        ink: Hsla,
    ) -> Self {
        Self {
            rest,
            hover: Face {
                background: dimmed(rest.background),
                text: dimmed(rest.text),
                line: dimmed(rest.line),
            },
            ring: ink,
        }
    }
}

fn dimmed(color: Hsla) -> Hsla {
    Hsla {
        l: color.l * HOVER_BRIGHTNESS,
        ..color
    }
}
