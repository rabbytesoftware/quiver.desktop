use crate::color::Color;
use crate::contrast::{contrast, ink_on};
use crate::oklch::Oklch;

const TEXT: f32 = 4.5;
const FADED_TEXT: f32 = 3.8;
const FADED: f32 = 0.75;
const STEP: f32 = 0.002;
const STEPS: u16 = 250;

pub(super) fn legible(color: Color) -> Color {
    if bears_text(color) {
        return color;
    }
    let own = Oklch::of(color);
    let lit = |l: f32| Oklch { l, ..own }.to_color();
    (1..=STEPS)
        .map(|step| f32::from(step) * STEP)
        .flat_map(|off| [lit(own.l - off), lit(own.l + off)])
        .find(|moved| bears_text(*moved))
        .unwrap_or(color)
}

fn bears_text(ground: Color) -> bool {
    let ink = ink_on(&[ground]);
    let faded = ink.with_alpha(FADED).over(ground);
    contrast(ink, ground) >= TEXT && contrast(faded, ground) >= FADED_TEXT
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST_MOVED: f32 = 0.06;
    const SAME_HUE: f32 = 1.5;
    const GREY: f32 = 0.001;

    fn of_every_kind() -> impl Iterator<Item = Oklch> {
        let hues = (0..36_u8).map(|step| f32::from(step) * 10.0);
        hues.flat_map(|hue| {
            let lights = (10..47_u8).map(|step| f32::from(step) / 50.0);
            lights.flat_map(move |light| {
                [0.0, 0.03, 0.06, 0.12, 0.2].map(|chroma| Oklch::new(light, chroma, hue))
            })
        })
    }

    #[test]
    fn text_reads_on_every_colour_and_only_its_lightness_gave_way_and_only_a_little() {
        for color in of_every_kind().map(Oklch::to_color) {
            let found = legible(color);
            assert!(bears_text(found), "{color:?}: {found:?}");
            let (before, after) = (Oklch::of(color), Oklch::of(found));
            let moved = (before.l - after.l).abs();
            let turned = (after.h - before.h + 180.0).rem_euclid(360.0) - 180.0;
            assert!(moved <= MOST_MOVED, "{before:?}: {after:?}");
            let is_grey = before.c < GREY;
            assert!(is_grey || turned.abs() < SAME_HUE, "{before:?}: {after:?}");
        }
    }

    #[test]
    fn a_colour_that_bears_text_stays_as_it_is() {
        for bytes in [
            [255, 127, 80],
            [20, 33, 80],
            [245, 181, 10],
            [125, 200, 250],
            [0, 0, 0],
            [26, 26, 35],
            [34, 34, 37],
            [96, 77, 63],
        ] {
            let color = Color::from_bytes(bytes);
            assert_eq!(legible(color), color, "{bytes:?}");
        }
    }
}
