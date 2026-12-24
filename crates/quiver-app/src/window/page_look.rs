use gpui::{App, Hsla, Rgba};
use quiver_platform::Colour;
use quiver_ui::ActiveQuiver as _;

use crate::services::{tone_of, PageLook};

pub(super) fn look(cx: &App) -> PageLook {
    PageLook {
        tone: tone_of(cx.quiver().mode),
        before_it_draws: colour_of(cx.quiver().palette.background),
    }
}

fn colour_of(colour: Hsla) -> Colour {
    let Rgba { r, g, b, .. } = colour.to_rgb();
    let [red, green, blue] = [r, g, b].map(|part| (part * f32::from(u8::MAX)).round() as u8);
    Colour { red, green, blue }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::*;

    #[test]
    fn a_page_waits_on_the_very_colour_of_the_window() {
        for (hex, wanted) in [
            (0x000000, [0, 0, 0]),
            (0xffffff, [255, 255, 255]),
            (0x1a2b3c, [0x1a, 0x2b, 0x3c]),
        ] {
            let Colour { red, green, blue } = colour_of(rgb(hex).into());
            assert_eq!([red, green, blue], wanted);
        }
    }
}
