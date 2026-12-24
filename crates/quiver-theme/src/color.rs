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

    pub fn with_alpha(
        self,
        a: f32,
    ) -> Self {
        Self { a, ..self }
    }

    pub fn faded(
        self,
        share: f32,
    ) -> Self {
        self.with_alpha(self.a * share)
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
        let [r, g, b] = self.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    pub(crate) fn linear(self) -> [f32; 3] {
        [self.r, self.g, self.b].map(decode)
    }

    pub(crate) fn from_linear(
        channels: [f32; 3],
        a: f32,
    ) -> Self {
        let [r, g, b] = channels.map(encode);
        Self { r, g, b, a }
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
    fn a_see_through_colour_mixes_with_what_is_under_it() {
        let half = Color::WHITE.with_alpha(0.6).over(Color::BLACK);
        assert!((half.r - 0.6).abs() < 1e-6, "{half:?}");
        assert!((half.a - 1.0).abs() < 1e-6, "{half:?}");
    }

    #[test]
    fn white_and_black_are_the_ends_of_luminance() {
        let ends = [Color::BLACK, Color::WHITE].map(Color::luminance);
        assert_eq!(ends, [0.0, 1.0]);
    }
}
