use gpui::Global;
use quiver_theme::gradient::Backing;
use quiver_theme::{DrawnTone, Mode, Tokens};

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuiverTheme {
    pub mode: Mode,
    pub backing: Backing,
    pub palette: Palette,
    pub(crate) drawn: DrawnTone,
}

impl Global for QuiverTheme {}

impl QuiverTheme {
    pub fn new(
        mode: Mode,
        backing: Backing,
        tokens: &Tokens,
    ) -> Self {
        Self {
            mode,
            backing,
            palette: Palette::of(tokens),
            drawn: tokens.drawn,
        }
    }

    pub fn is_dark(&self) -> bool {
        self.mode == Mode::Dark
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::palette::hsla;

    #[test]
    fn the_palette_is_the_tokens_it_was_given() {
        for mode in [Mode::Light, Mode::Dark] {
            let tokens = Tokens::neutral(mode, Backing::Opaque);
            let theme = QuiverTheme::new(mode, Backing::Opaque, &tokens);
            assert_eq!(theme.palette.pane, hsla(tokens.pane));
            assert_eq!(theme.palette.dot_ok, hsla(tokens.signals.dot_ok));
            assert_eq!(theme.is_dark(), mode == Mode::Dark);
        }
    }
}
