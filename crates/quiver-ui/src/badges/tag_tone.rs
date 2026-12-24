use gpui::Hsla;

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TagTone {
    #[default]
    Muted,
    Positive,
    Negative,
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
        ] {
            assert_eq!(tone.text(&palette), wanted, "{tone:?}");
        }
    }
}
