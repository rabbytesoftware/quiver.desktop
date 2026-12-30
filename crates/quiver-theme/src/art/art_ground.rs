use crate::art::drawn_tone::DrawnTone;
use crate::art::legible::legible;
use crate::art::surface::Surface;
use crate::color::Color;
use crate::mode::Mode;
use crate::tint::Tint;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArtGround {
    OfIcon(Color),
    OfHue(f32),
    Neutral,
}

impl ArtGround {
    pub fn card(
        self,
        mode: Mode,
    ) -> Surface {
        self.painted(DrawnTone::card(mode))
    }

    pub fn banner(
        self,
        mode: Mode,
    ) -> Surface {
        self.painted(DrawnTone::banner(mode))
    }

    pub fn letter(self) -> Color {
        let tint = match self {
            Self::OfIcon(color) => Tint::of(color),
            Self::OfHue(hue) => Tint::of_hue(hue),
            Self::Neutral => Tint::GREY,
        };
        DrawnTone::LETTER.of(tint)
    }

    fn painted(
        self,
        tone: DrawnTone,
    ) -> Surface {
        Surface::flat(match self {
            Self::OfIcon(color) => legible(color),
            Self::OfHue(hue) => tone.of(Tint::of_hue(hue)),
            Self::Neutral => DrawnTone::NEUTRAL.of(Tint::GREY),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;
    use crate::oklch::Oklch;

    const CORAL: [u8; 3] = [255, 127, 80];
    const NAVY: [u8; 3] = [20, 33, 80];
    const GOLD: [u8; 3] = [245, 181, 10];
    const LIGHT_BLUE: [u8; 3] = [125, 200, 250];
    const BLACK: [u8; 3] = [0, 0, 0];
    const NIGHT: [u8; 3] = [26, 26, 35];
    const BROWN: [u8; 3] = [96, 77, 63];
    const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
    const NEAR: f32 = 0.02;
    const OPACITIES: [f32; 4] = [1.0, 0.86, 0.8, 0.75];

    fn apart(
        one: Color,
        other: Color,
    ) -> f32 {
        let place = |color| {
            let Oklch { l, c, h, .. } = Oklch::of(color);
            let hue = h.to_radians();
            [l, c * hue.cos(), c * hue.sin()]
        };
        let pairs = place(one).into_iter().zip(place(other));
        pairs.map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt()
    }

    fn assert_reads(ground: &Surface) {
        for opacity in OPACITIES {
            let text = ground.ink().with_alpha(opacity).over(ground.bottom());
            let ratio = contrast(text, ground.bottom());
            let needed = if opacity < 1.0 { 3.8 } else { 4.5 };
            assert!(ratio >= needed, "{ground:?} at {opacity}: {ratio}");
        }
    }

    #[test]
    fn the_ground_is_the_colour_of_the_icon_on_every_place_and_in_both_modes() {
        for bytes in [CORAL, NAVY, GOLD, LIGHT_BLUE, BLACK, NIGHT, BROWN] {
            let icon = Color::from_bytes(bytes);
            let ground = ArtGround::OfIcon(icon);
            for mode in MODES {
                for surface in [ground.card(mode), ground.banner(mode)] {
                    let off = apart(surface.bottom(), icon);
                    assert!(off < NEAR, "{bytes:?} {mode:?}: {off}");
                    assert_reads(&surface);
                }
            }
        }
    }

    #[test]
    fn a_neutral_ground_has_no_colour_and_is_the_same_everywhere() {
        let ground = ArtGround::Neutral;
        let one = ground.card(Mode::Light);
        for mode in MODES {
            assert_eq!([ground.card(mode), ground.banner(mode)], [one, one]);
        }
        assert!(Oklch::of(one.bottom()).c < 0.001, "{one:?}");
        assert_reads(&one);
    }

    #[test]
    fn a_ground_made_from_a_hue_keeps_it_and_bears_its_text() {
        for hue in (0..72_u8).map(|step| f32::from(step) * 5.0) {
            for mode in MODES {
                let ground = ArtGround::OfHue(hue);
                for surface in [ground.card(mode), ground.banner(mode)] {
                    let found = Oklch::of(surface.bottom()).h;
                    let turned = (found - hue + 180.0).rem_euclid(360.0) - 180.0;
                    assert!(turned.abs() < 1.0, "{hue} {mode:?}: {found}");
                    assert_reads(&surface);
                }
            }
        }
    }
}
