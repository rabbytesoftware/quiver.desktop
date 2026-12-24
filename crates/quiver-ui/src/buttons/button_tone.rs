use gpui::Hsla;
use quiver_theme::Oklch;

use crate::buttons::banner_role::BannerRole;
use crate::buttons::button_look::ButtonLook;
use crate::style::palette::{hsla, Palette};

const DESTRUCTIVE_LINE: Oklch = Oklch::alpha(0.55, 0.2, 25.0, 0.45);

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ButtonTone {
    #[default]
    Plain,
    Destructive,
    Banner(BannerRole, Hsla),
}

impl ButtonTone {
    pub(crate) fn look(
        self,
        palette: &Palette,
    ) -> ButtonLook {
        match self {
            Self::Plain => ButtonLook::on_page(palette, palette.foreground, palette.line),
            Self::Destructive => ButtonLook::on_page(
                palette,
                palette.destructive,
                hsla(DESTRUCTIVE_LINE.to_color()),
            ),
            Self::Banner(role, ink) => ButtonLook::on_banner(role.face(palette, ink), ink),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{transparent_black, white};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::buttons::face::Face;

    fn palette() -> Palette {
        Palette::of(&Tokens::neutral(Mode::Light, Backing::Opaque))
    }

    fn banner(
        role: BannerRole,
        ink: Hsla,
    ) -> Face {
        ButtonTone::Banner(role, ink).look(&palette()).rest
    }

    #[test]
    fn a_button_on_the_page_is_a_line_with_no_fill() {
        for tone in [ButtonTone::Plain, ButtonTone::Destructive] {
            let look = tone.look(&palette());
            assert_eq!(look.rest.background, transparent_black());
            assert_eq!(look.hover.background, palette().soft);
        }
    }

    #[test]
    fn the_main_button_of_a_banner_takes_the_banners_ink() {
        let dark_ink = palette().foreground;
        assert_eq!(banner(BannerRole::Main, white()).background, white());
        assert_eq!(banner(BannerRole::Main, white()).text, palette().on_white);
        assert_eq!(banner(BannerRole::Main, dark_ink).background, dark_ink);
        assert_eq!(banner(BannerRole::Main, dark_ink).text, white());
    }

    #[test]
    fn a_destructive_button_keeps_its_line_in_both_modes() {
        for mode in [Mode::Light, Mode::Dark] {
            let palette = Palette::of(&Tokens::neutral(mode, Backing::Opaque));
            let rest = ButtonTone::Destructive.look(&palette).rest;
            assert_eq!(rest.line, hsla(DESTRUCTIVE_LINE.to_color()), "{mode:?}");
            assert_eq!(rest.text, palette.destructive, "{mode:?}");
        }
    }
}
