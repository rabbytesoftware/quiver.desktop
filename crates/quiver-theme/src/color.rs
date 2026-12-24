use std::f32::consts::TAU;

const CHANNEL_MAX: f32 = 255.0;
const LINEAR_KNEE: f32 = 0.003_130_8;
const ENCODED_KNEE: f32 = 0.040_45;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const OPAQUE: f32 = 1.0;
    pub const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: Color = Color::rgba(0.0, 0.0, 0.0, 1.0);

    pub const fn rgba(
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    ) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_bytes([r, g, b]: [u8; 3]) -> Self {
        let share = |channel: u8| f32::from(channel) / CHANNEL_MAX;
        Self::rgba(share(r), share(g), share(b), 1.0)
    }

    pub fn to_rgba8(self) -> u32 {
        let byte = |channel: f32| (channel.clamp(0.0, 1.0) * CHANNEL_MAX).round() as u32;
        (byte(self.r) << 24) | (byte(self.g) << 16) | (byte(self.b) << 8) | byte(self.a)
    }

    pub fn with_alpha(
        self,
        a: f32,
    ) -> Self {
        Self { a, ..self }
    }

    pub fn over(
        self,
        ground: Color,
    ) -> Self {
        let mix = |top: f32, under: f32| top * self.a + under * (1.0 - self.a);
        Self {
            r: mix(self.r, ground.r),
            g: mix(self.g, ground.g),
            b: mix(self.b, ground.b),
            a: mix(1.0, ground.a),
        }
    }

    pub fn luminance(self) -> f32 {
        0.2126 * decode(self.r) + 0.7152 * decode(self.g) + 0.0722 * decode(self.b)
    }
}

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
        let (r, g, b) = (decode(color.r), decode(color.g), decode(color.b));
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
        let hue = self.h.to_radians();
        let (green_red, blue_yellow) = (self.c * hue.cos(), self.c * hue.sin());
        let long = (self.l + 0.396_337_78 * green_red + 0.215_803_76 * blue_yellow).powi(3);
        let medium = (self.l - 0.105_561_346 * green_red - 0.063_854_17 * blue_yellow).powi(3);
        let short = (self.l - 0.089_484_18 * green_red - 1.291_485_5 * blue_yellow).powi(3);
        Color {
            r: encode(4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short),
            g: encode(-1.268_438 * long + 2.609_757_4 * medium - 0.341_319_4 * short),
            b: encode(-0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short),
            a: self.a,
        }
    }
}

fn encode(linear: f32) -> f32 {
    let value = linear.clamp(0.0, 1.0);
    if value <= LINEAR_KNEE {
        return 12.92 * value;
    }
    1.055 * value.powf(1.0 / 2.4) - 0.055
}

fn decode(encoded: f32) -> f32 {
    if encoded <= ENCODED_KNEE {
        return encoded / 12.92;
    }
    ((encoded + 0.055) / 1.055).powf(2.4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_and_black_are_the_ends_of_lightness() {
        assert_eq!(Oklch::new(1.0, 0.0, 0.0).to_color().to_rgba8(), 0xFFFF_FFFF);
        assert_eq!(Oklch::new(0.0, 0.0, 0.0).to_color().to_rgba8(), 0x0000_00FF);
    }

    #[test]
    fn a_neutral_grey_matches_its_known_bytes() {
        let grey = Oklch::new(0.145, 0.0, 0.0).to_color().to_rgba8();
        assert_eq!(grey >> 8, 0x0A_0A_0A);
    }

    #[test]
    fn a_colour_measured_in_oklch_comes_back_as_itself() {
        for bytes in [[29, 172, 208], [33, 3, 63], [255, 255, 255], [67, 11, 12]] {
            let color = Color::from_bytes(bytes);
            let back = Oklch::of(color).to_color();
            assert_eq!(back.to_rgba8(), color.to_rgba8(), "{bytes:?}");
        }
    }

    #[test]
    fn a_measured_colour_has_the_hue_and_chroma_the_boards_give_it() {
        let docker = Oklch::of(Color::from_bytes([29, 100, 237]));
        assert!((docker.h - 262.0).abs() < 1.0, "{docker:?}");
        assert!((docker.c - 0.218).abs() < 0.002, "{docker:?}");
    }

    #[test]
    fn a_see_through_colour_mixes_with_what_is_under_it() {
        let half = Color::WHITE.with_alpha(0.6).over(Color::BLACK);
        assert!((half.r - 0.6).abs() < 1e-6, "{half:?}");
        assert!((half.a - 1.0).abs() < 1e-6, "{half:?}");
    }
}
