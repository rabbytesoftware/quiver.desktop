use gpui::{transparent_black, white, Hsla};
use quiver_theme::Oklch;

use crate::buttons::face::Face;
use crate::style::palette::{hsla, Palette};

const LINE_OPACITY: f32 = 0.45;
const STOP_LINE_OPACITY: f32 = 0.3;
const STOP_BACKGROUND: Oklch = Oklch::alpha(0.2, 0.08, 25.0, 0.55);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerRole {
    Main,
    Other,
    Stop,
}

impl BannerRole {
    pub(crate) fn face(
        self,
        palette: &Palette,
        ink: Hsla,
    ) -> Face {
        match self {
            Self::Main if ink == white() => Face {
                background: white(),
                text: palette.on_white,
                line: transparent_black(),
            },
            Self::Main => Face {
                background: ink,
                text: white(),
                line: transparent_black(),
            },
            Self::Other => Face {
                background: transparent_black(),
                text: ink,
                line: ink.opacity(LINE_OPACITY),
            },
            Self::Stop => Face {
                background: hsla(STOP_BACKGROUND.to_color()),
                text: white(),
                line: white().opacity(STOP_LINE_OPACITY),
            },
        }
    }
}
