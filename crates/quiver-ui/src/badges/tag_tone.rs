use gpui::{transparent_black, white, Hsla};
use quiver_theme::Oklch;

use crate::style::palette::{hsla, Palette};

const BANNER_WASH: Oklch = Oklch::alpha(0.2, 0.1, 25.0, 0.55);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TagTone {
    #[default]
    Muted,
    Positive,
    Negative,
    OnBanner,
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
            Self::OnBanner => white(),
        }
    }

    pub(crate) fn background_and_line(
        self,
        palette: &Palette,
    ) -> (Hsla, Hsla) {
        match self {
            Self::OnBanner => (hsla(BANNER_WASH.to_color()), transparent_black()),
            Self::Muted | Self::Positive | Self::Negative => (transparent_black(), palette.line),
        }
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    #[test]
    fn each_tone_writes_in_its_own_colour() {
        let palette = Palette::of(&Tokens::neutral(Mode::Dark, Backing::Opaque));
        for (tone, wanted) in [
            (TagTone::Muted, palette.muted_foreground),
            (TagTone::Positive, palette.positive),
            (TagTone::Negative, palette.negative),
            (TagTone::OnBanner, white()),
        ] {
            assert_eq!(tone.text(&palette), wanted, "{tone:?}");
        }
    }
}
