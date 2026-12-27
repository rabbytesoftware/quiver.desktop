use crate::color::Color;
use crate::mode::Mode;
use crate::oklch::Oklch;
use crate::tint::Tint;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct DrawnTone {
    lightness: f32,
    chroma: f32,
}

impl DrawnTone {
    pub(super) const NEUTRAL: DrawnTone = DrawnTone {
        lightness: 0.44,
        chroma: 0.0,
    };

    pub(super) const LETTER: DrawnTone = DrawnTone {
        lightness: 0.45,
        chroma: 0.17,
    };

    pub(super) fn card(mode: Mode) -> Self {
        let (lightness, chroma) = match mode {
            Mode::Light => (0.5, 0.15),
            Mode::Dark => (0.38, 0.11),
        };
        Self { lightness, chroma }
    }

    pub(super) fn banner(mode: Mode) -> Self {
        let lightness = match mode {
            Mode::Light => 0.44,
            Mode::Dark => 0.34,
        };
        Self {
            lightness,
            chroma: 0.14,
        }
    }

    pub(super) fn of(
        self,
        tint: Tint,
    ) -> Color {
        let chroma = self.chroma * tint.strength();
        Oklch::new(self.lightness, chroma, tint.hue()).to_color()
    }
}
