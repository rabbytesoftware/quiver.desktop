use std::f32::consts::TAU;

use crate::color::Color;

const HALVINGS: usize = 24;
const ROUNDING: f32 = 1e-4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
    pub a: f32,
}

impl Oklch {
    pub const fn new(
        l: f32,
        c: f32,
        h: f32,
    ) -> Self {
        Self { l, c, h, a: 1.0 }
    }

    pub const fn alpha(
        l: f32,
        c: f32,
        h: f32,
        a: f32,
    ) -> Self {
        Self { l, c, h, a }
    }

    pub fn of(color: Color) -> Self {
        let [r, g, b] = color.linear();
        let long = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let medium = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let short = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        let l = 0.210_454_26 * long + 0.793_617_8 * medium - 0.004_072_047 * short;
        let green_red = 1.977_998_5 * long - 2.428_592_2 * medium + 0.450_593_7 * short;
        let blue_yellow = 0.025_904_037 * long + 0.782_771_77 * medium - 0.808_675_77 * short;
        Self {
            l,
            c: green_red.hypot(blue_yellow),
            h: blue_yellow.atan2(green_red).rem_euclid(TAU).to_degrees(),
            a: color.a,
        }
    }

    pub fn to_color(self) -> Color {
        let channels = self.linear();
        if can_be_shown(channels) {
            return Color::from_linear(channels, self.a);
        }
        let range = (0..HALVINGS).fold([0.0, self.c], |range, _| self.nearer(range));
        Color::from_linear(
            Self {
                c: range[0],
                ..self
            }
            .linear(),
            self.a,
        )
    }

    fn nearer(
        self,
        [shown, beyond]: [f32; 2],
    ) -> [f32; 2] {
        let c = shown.midpoint(beyond);
        if can_be_shown(Self { c, ..self }.linear()) {
            return [c, beyond];
        }
        [shown, c]
    }

    fn linear(self) -> [f32; 3] {
        let hue = self.h.to_radians();
        let (green_red, blue_yellow) = (self.c * hue.cos(), self.c * hue.sin());
        let long = (self.l + 0.396_337_78 * green_red + 0.215_803_76 * blue_yellow).powi(3);
        let medium = (self.l - 0.105_561_346 * green_red - 0.063_854_17 * blue_yellow).powi(3);
        let short = (self.l - 0.089_484_18 * green_red - 1.291_485_5 * blue_yellow).powi(3);
        [
            4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short,
            -1.268_438 * long + 2.609_757_4 * medium - 0.341_319_4 * short,
            -0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short,
        ]
    }
}

fn can_be_shown(channels: [f32; 3]) -> bool {
    let shown = -ROUNDING..=1.0 + ROUNDING;
    channels.iter().all(|channel| shown.contains(channel))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF_A_BYTE: f32 = 0.5 / 255.0;

    fn assert_same(
        found: Color,
        wanted: Color,
    ) {
        let channels = |color: Color| [color.r, color.g, color.b, color.a];
        let pairs = channels(found).into_iter().zip(channels(wanted));
        let is_same = pairs.into_iter().all(|(a, b)| (a - b).abs() < HALF_A_BYTE);
        assert!(is_same, "{found:?}, not {wanted:?}");
    }

    #[test]
    fn white_and_black_are_the_ends_of_lightness() {
        assert_same(Oklch::new(1.0, 0.0, 0.0).to_color(), Color::WHITE);
        assert_same(Oklch::new(0.0, 0.0, 0.0).to_color(), Color::BLACK);
    }

    #[test]
    fn a_neutral_grey_matches_its_known_bytes() {
        let grey = Oklch::new(0.145, 0.0, 0.0).to_color();
        assert_same(grey, Color::from_bytes([10, 10, 10]));
    }

    #[test]
    fn a_colour_measured_in_oklch_comes_back_as_itself() {
        for bytes in [[29, 172, 208], [33, 3, 63], [255, 255, 255], [67, 11, 12]] {
            let color = Color::from_bytes(bytes);
            assert_same(Oklch::of(color).to_color(), color);
        }
    }

    #[test]
    fn a_colour_no_screen_shows_keeps_its_hue_and_lightness_and_loses_chroma() {
        for step in 0..72_u8 {
            let asked = Oklch::new(0.44, 0.3, f32::from(step) * 5.0);
            let found = Oklch::of(asked.to_color());
            let turned = (found.h - asked.h + 180.0).rem_euclid(360.0) - 180.0;
            let is_kept = turned.abs() < 1.0 && (found.l - asked.l).abs() < 0.005;
            assert!(is_kept && found.c < asked.c, "{asked:?}: {found:?}");
            let more = Oklch::new(asked.l, found.c + 0.005, asked.h);
            assert!(!can_be_shown(more.linear()), "{asked:?} could be stronger");
        }
    }

    #[test]
    fn a_measured_colour_has_the_hue_and_chroma_the_boards_give_it() {
        let docker = Oklch::of(Color::from_bytes([29, 100, 237]));
        assert!((docker.h - 262.0).abs() < 1.0, "{docker:?}");
        assert!((docker.c - 0.218).abs() < 0.002, "{docker:?}");
    }
}
