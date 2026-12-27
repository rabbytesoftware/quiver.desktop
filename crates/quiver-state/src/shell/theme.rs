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
    use crate::theme::{ArtCache, ArtColors, NamedArt, PageArt};
    use crate::tile::hue_for;

    const RED: Color = Color::rgba(0.9, 0.1, 0.1, 1.0);
    const VIOLET: Color = Color::rgba(0.4, 0.1, 0.8, 1.0);
    const GREEN: Color = Color::rgba(0.1, 0.7, 0.2, 1.0);
    const ORANGE: Color = Color::rgba(0.9, 0.5, 0.1, 1.0);
    const BLUE: Color = Color::rgba(0.1, 0.2, 0.9, 1.0);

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

    fn art(name: &str) -> PageArt {
        PageArt {
            namespace: format!("github.com/a/{name}"),
            banner: None,
            icon: Some(name.into()),
        }
    }

    fn painted(color: Color) -> ArtColors {
        ArtColors {
            surface: None,
            edge: None,
            dominant: Some(color),
            tone: None,
        }
    }

    fn tint_on(
        named: &NamedArt,
        cache: &mut ArtCache,
        theme: &mut WindowTheme,
    ) -> Tint {
        cache.remember_opened(named);
        theme.wear(cache.shown(named).expect("art that was read"));
        theme.tint()
    }

    fn with_read_art() -> ArtCache {
        let mut cache = ArtCache::default();
        let banner = ArtColors {
            edge: Some(RED),
            ..painted(BLUE)
        };
        cache.keep("banner", Some(banner));
        for (picture, color) in [
            ("opened", VIOLET),
            ("featured", GREEN),
            ("searched", ORANGE),
            ("downloading", BLUE),
        ] {
            cache.keep(picture, Some(painted(color)));
        }
        cache
    }

    #[test]
    fn auto_takes_what_each_page_names_and_else_the_last_arrow_opened() {
        let collection = "github.com/a/collection";
        let hue = f32::from(hue_for(collection) % 360);
        let opened = Tint::of(VIOLET);
        let pages = [
            ("start", NamedArt::Nothing, Tint::UNFOCUSED),
            (
                "discover at the start",
                NamedArt::Shown(art("featured")),
                Tint::of(GREEN),
            ),
            ("library", NamedArt::Nothing, Tint::UNFOCUSED),
            ("arrow", NamedArt::Opened(art("opened")), opened),
            ("library", NamedArt::Nothing, opened),
            (
                "discover",
                NamedArt::Shown(art("featured")),
                Tint::of(GREEN),
            ),
            (
                "search in an app",
                NamedArt::Shown(art("searched")),
                Tint::of(ORANGE),
            ),
            (
                "collection",
                NamedArt::of_collection(collection, [None, None]),
                Tint::of_hue(hue),
            ),
            (
                "collection with a banner",
                NamedArt::of_collection(collection, [Some("banner"), None]),
                Tint::of(RED),
            ),
            (
                "head of the queue",
                NamedArt::Shown(art("downloading")),
                Tint::of(BLUE),
            ),
            ("settings", NamedArt::Nothing, opened),
        ];
        let (mut cache, mut theme) = (with_read_art(), auto());
        for (page, named, wanted) in pages {
            assert_eq!(tint_on(&named, &mut cache, &mut theme), wanted, "{page}");
        }
    }

    #[test]
    fn picking_auto_in_settings_wears_the_arrow_opened_while_manual_was_on() {
        let (mut cache, mut theme) = (with_read_art(), auto());
        theme.choice.mode = ThemeMode::Manual;
        tint_on(&NamedArt::Opened(art("opened")), &mut cache, &mut theme);
        let shown = tint_on(&NamedArt::Nothing, &mut cache, &mut theme);
        theme.choice.mode = ThemeMode::Auto;
        let look = conditions(Mode::Light, Backing::Opaque);
        let wanted = Tint::of(VIOLET).tokens(Mode::Light, Backing::Opaque);
        assert_eq!(theme.tokens(shown, Mode::Light, look), wanted);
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
