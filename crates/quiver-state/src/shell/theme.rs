use quiver_theme::gradient::Conditions;
use quiver_theme::{painted_tokens, Mode, Tint, Tokens, WindowCoat};

use crate::theme::{ShownArt, ThemeChoice, ThemeMode};

#[derive(Debug, Clone, PartialEq)]
pub struct WindowTheme {
    pub choice: ThemeChoice,
    tint: Tint,
}

impl WindowTheme {
    pub fn new(choice: ThemeChoice) -> Self {
        Self {
            choice,
            tint: Tint::UNFOCUSED,
        }
    }

    pub fn tint(&self) -> Tint {
        self.tint
    }

    pub fn wear(
        &mut self,
        art: ShownArt,
    ) {
        self.tint = match art {
            ShownArt::Nothing => Tint::UNFOCUSED,
            ShownArt::NoPicture { hue } => Tint::of_hue(hue),
            ShownArt::Grey => self.tint.drained(),
            ShownArt::Colored(color) => Tint::of(color),
        };
    }

    pub fn tokens(
        &self,
        shown: Tint,
        mode: Mode,
        conditions: Conditions,
    ) -> Tokens {
        match self.choice.mode {
            ThemeMode::Auto => shown.tokens(mode, conditions.backing()),
            ThemeMode::Manual => painted_tokens(&self.choice.manual.look, conditions),
        }
    }

    pub fn coat(
        &self,
        shown: Tint,
        conditions: Conditions,
    ) -> WindowCoat {
        match self.choice.mode {
            ThemeMode::Auto => WindowCoat::tinted(shown, conditions),
            ThemeMode::Manual => WindowCoat::painted(&self.choice.manual.look, conditions),
        }
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::{pages, Backing};
    use quiver_theme::{conditions, Color};

    use super::*;

    const VIOLET: Color = Color::rgba(0.4, 0.1, 0.8, 1.0);

    fn auto() -> WindowTheme {
        WindowTheme::new(ThemeChoice::default())
    }

    #[test]
    fn auto_wears_the_art_on_screen() {
        let cases = [
            (ShownArt::Colored(VIOLET), Tint::of(VIOLET)),
            (ShownArt::NoPicture { hue: 40.0 }, Tint::of_hue(40.0)),
            (ShownArt::Nothing, Tint::UNFOCUSED),
        ];
        let mut theme = auto();
        for (art, wanted) in cases {
            theme.wear(art);
            assert_eq!(theme.tint(), wanted, "{art:?}");
        }
    }

    #[test]
    fn grey_art_keeps_the_hue_it_came_from() {
        let mut theme = auto();
        theme.wear(ShownArt::Colored(VIOLET));
        theme.wear(ShownArt::Grey);
        assert!(theme.tint().is_grey());
        assert_eq!(theme.tint().hue(), Tint::of(VIOLET).hue());
    }

    #[test]
    fn auto_dresses_the_window_in_the_tint_and_manual_in_what_was_made() {
        let look = conditions(Mode::Dark, Backing::Opaque);
        let shown = Tint::of(VIOLET);
        let mut theme = auto();
        assert_eq!(
            theme.tokens(shown, Mode::Dark, look),
            shown.tokens(Mode::Dark, Backing::Opaque)
        );
        assert_eq!(theme.coat(shown, look), WindowCoat::tinted(shown, look));
        theme.choice.mode = ThemeMode::Manual;
        let made = &mut theme.choice.manual.look;
        made.field_mut().apply(&pages()[2][3]);
        let wanted = (painted_tokens(made, look), WindowCoat::painted(made, look));
        let worn = (
            theme.tokens(shown, Mode::Dark, look),
            theme.coat(shown, look),
        );
        assert_eq!(worn, wanted);
    }
}
