use gpui::Hsla;

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeTone {
    #[default]
    Plain,
    Attention,
}

impl BadgeTone {
    pub(crate) fn text(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Plain => palette.foreground,
            Self::Attention => palette.attention,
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
            (BadgeTone::Plain, palette.foreground),
            (BadgeTone::Attention, palette.attention),
        ] {
            assert_eq!(tone.text(&palette), wanted, "{tone:?}");
        }
    }
}
