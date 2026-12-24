use gpui::{transparent_black, white, Hsla};
use quiver_theme::Oklch;

use crate::style::palette::{hsla, Palette};

const DESTRUCTIVE_LINE_OPACITY: f32 = 0.45;
const BANNER_LINE_OPACITY: f32 = 0.45;
const STOP_LINE_OPACITY: f32 = 0.3;
const HOVER_BRIGHTNESS: f32 = 0.94;
const STOP_BACKGROUND: Oklch = Oklch::alpha(0.2, 0.08, 25.0, 0.55);

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ButtonTone {
    #[default]
    Plain,
    Destructive,
    Banner(BannerRole, Hsla),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerRole {
    Main,
    Other,
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Face {
    pub background: Hsla,
    pub text: Hsla,
    pub line: Hsla,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ButtonLook {
    pub rest: Face,
    pub hover: Face,
    pub ring: Hsla,
}

impl ButtonTone {
    pub(crate) fn look(
        self,
        palette: &Palette,
    ) -> ButtonLook {
        match self {
            Self::Plain => on_page(palette, palette.foreground, palette.line),
            Self::Destructive => on_page(
                palette,
                palette.destructive,
                palette.destructive.opacity(DESTRUCTIVE_LINE_OPACITY),
            ),
            Self::Banner(role, ink) => on_banner(role.face(palette, ink), ink),
        }
    }
}

impl BannerRole {
    fn face(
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
                line: ink.opacity(BANNER_LINE_OPACITY),
            },
            Self::Stop => Face {
                background: hsla(STOP_BACKGROUND.to_color()),
                text: white(),
                line: white().opacity(STOP_LINE_OPACITY),
            },
        }
    }
}

fn on_page(
    palette: &Palette,
    text: Hsla,
    line: Hsla,
) -> ButtonLook {
    let rest = Face {
        background: transparent_black(),
        text,
        line,
    };
    ButtonLook {
        rest,
        hover: Face {
            background: palette.soft,
            ..rest
        },
        ring: palette.tint,
    }
}

fn on_banner(
    rest: Face,
    ink: Hsla,
) -> ButtonLook {
    ButtonLook {
        rest,
        hover: Face {
            background: dimmed(rest.background),
            text: dimmed(rest.text),
            line: dimmed(rest.line),
        },
        ring: ink,
    }
}

fn dimmed(color: Hsla) -> Hsla {
    Hsla {
        l: color.l * HOVER_BRIGHTNESS,
        ..color
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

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
}
