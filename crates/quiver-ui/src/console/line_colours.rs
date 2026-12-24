use gpui::{transparent_black, Hsla};
use quiver_theme::{Mode, Oklch};

use crate::console::line_look::LineLook;
use crate::style::palette::{hsla, Palette};

const WARNING_WASH: Oklch = Oklch::alpha(0.8, 0.14, 85.0, 0.1);
const WARNING_EDGE: Oklch = Oklch::new(0.7, 0.15, 80.0);
const WARNING_CHIP: Oklch = Oklch::alpha(0.8, 0.14, 85.0, 0.35);
const WARNING_INK: Oklch = Oklch::new(0.45, 0.12, 75.0);
const WARNING_INK_IN_THE_DARK: Oklch = Oklch::new(0.85, 0.12, 85.0);
const ERROR_WASH: Oklch = Oklch::alpha(0.65, 0.2, 25.0, 0.1);
const ERROR_EDGE: Oklch = Oklch::new(0.6, 0.2, 25.0);
const ERROR_CHIP: Oklch = Oklch::alpha(0.65, 0.2, 25.0, 0.2);
const ERROR_INK: Oklch = Oklch::new(0.45, 0.2, 25.0);
const ERROR_INK_IN_THE_DARK: Oklch = Oklch::new(0.8, 0.14, 25.0);
const PLAIN_CHIP: f32 = 0.07;
const COMMAND_CHIP: f32 = 0.14;
const HOVER: f32 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LineColours {
    pub wash: Hsla,
    pub hover: Hsla,
    pub edge: Hsla,
    pub chip: Hsla,
    pub ink: Hsla,
}

impl LineColours {
    pub(super) fn of(
        look: LineLook,
        mode: Mode,
        palette: &Palette,
    ) -> Self {
        match look {
            LineLook::Plain => Self::quiet(
                palette.foreground.opacity(PLAIN_CHIP),
                palette.muted_foreground,
                palette,
            ),
            LineLook::Command => {
                Self::quiet(palette.tint.opacity(COMMAND_CHIP), palette.tint, palette)
            }
            LineLook::Warning => Self::marked(
                [WARNING_WASH, WARNING_EDGE, WARNING_CHIP],
                match mode {
                    Mode::Light => WARNING_INK,
                    Mode::Dark => WARNING_INK_IN_THE_DARK,
                },
            ),
            LineLook::Error => Self::marked(
                [ERROR_WASH, ERROR_EDGE, ERROR_CHIP],
                match mode {
                    Mode::Light => ERROR_INK,
                    Mode::Dark => ERROR_INK_IN_THE_DARK,
                },
            ),
        }
    }

    fn quiet(
        chip: Hsla,
        ink: Hsla,
        palette: &Palette,
    ) -> Self {
        Self {
            wash: transparent_black(),
            hover: palette.foreground.opacity(HOVER),
            edge: transparent_black(),
            chip,
            ink,
        }
    }

    fn marked(
        colours: [Oklch; 3],
        ink: Oklch,
    ) -> Self {
        let [wash, edge, chip] = colours.map(|colour| hsla(colour.to_color()));
        Self {
            wash,
            hover: wash,
            edge,
            chip,
            ink: hsla(ink.to_color()),
        }
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::Backing;
    use quiver_theme::Tokens;

    use super::*;

    #[test]
    fn a_warning_and_an_error_keep_their_wash_and_change_their_ink_with_the_mode() {
        let seen = |look, mode| {
            let palette = Palette::of(&Tokens::neutral(mode, Backing::Opaque));
            LineColours::of(look, mode, &palette)
        };
        for look in [LineLook::Warning, LineLook::Error] {
            let (light, dark) = (seen(look, Mode::Light), seen(look, Mode::Dark));
            assert_eq!(light.hover, light.wash, "{look:?}");
            assert_ne!(light.ink, dark.ink, "{look:?}");
            assert_eq!(
                LineColours {
                    ink: dark.ink,
                    ..light
                },
                dark,
                "{look:?}"
            );
        }
    }

    #[test]
    fn a_plain_line_and_a_command_have_no_wash_and_answer_the_pointer() {
        for mode in [Mode::Light, Mode::Dark] {
            let palette = Palette::of(&Tokens::neutral(mode, Backing::Opaque));
            for (look, ink) in [
                (LineLook::Plain, palette.muted_foreground),
                (LineLook::Command, palette.tint),
            ] {
                let seen = LineColours::of(look, mode, &palette);
                assert_eq!(
                    (seen.wash, seen.edge, seen.ink),
                    (transparent_black(), transparent_black(), ink)
                );
                assert_eq!(seen.hover, palette.foreground.opacity(HOVER));
            }
        }
    }
}
