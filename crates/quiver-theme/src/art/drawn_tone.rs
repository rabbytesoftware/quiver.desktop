use crate::color::Color;
use crate::mode::Mode;
use crate::oklch::Oklch;
use crate::tint::Tint;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawnTone {
    lightness: f32,
    chroma: f32,
}

impl DrawnTone {
    pub const LETTER: DrawnTone = DrawnTone {
        lightness: 0.45,
        chroma: 0.17,
    };

    pub fn card(mode: Mode) -> Self {
        let (lightness, chroma) = match mode {
            Mode::Light => (0.5, 0.15),
            Mode::Dark => (0.38, 0.11),
        };
        Self { lightness, chroma }
    }

    pub fn banner(mode: Mode) -> Self {
        let lightness = match mode {
            Mode::Light => 0.44,
            Mode::Dark => 0.34,
        };
        Self {
            lightness,
            chroma: 0.14,
        }
    }

    pub fn of(
        self,
        tint: Tint,
    ) -> Color {
        let chroma = self.chroma * tint.strength();
        Oklch::new(self.lightness, chroma, tint.hue()).to_color()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;

    const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
    const SAME_HUE: f32 = 1.0;
    const TEXT: f32 = 4.5;
    const FAINTEST_TEXT: f32 = 0.75;
    const FAINT: f32 = 3.0;

    fn hues() -> impl Iterator<Item = f32> {
        (0..72_u8).map(|step| f32::from(step) * 5.0)
    }

    fn apart(
        one: f32,
        other: f32,
    ) -> f32 {
        let turned = (one - other).rem_euclid(360.0);
        turned.min(360.0 - turned)
    }

    #[test]
    fn a_card_and_its_banner_have_the_hue_of_their_tint() {
        for (hue, mode) in hues().flat_map(|hue| MODES.map(|mode| (hue, mode))) {
            for tone in [DrawnTone::card(mode), DrawnTone::banner(mode)] {
                let found = Oklch::of(tone.of(Tint::of_hue(hue)));
                assert!(apart(found.h, hue) < SAME_HUE, "{hue} {mode:?}: {found:?}");
                let off = (found.l - tone.lightness).abs();
                assert!(off < 0.005, "{hue} {mode:?}: {found:?}");
            }
        }
    }

    #[test]
    fn a_grey_tint_gives_a_ground_without_colour() {
        for mode in MODES {
            for tone in [DrawnTone::card(mode), DrawnTone::banner(mode)] {
                let found = Oklch::of(tone.of(Tint::GREY));
                assert!(found.c < 0.001, "{mode:?}: {found:?}");
            }
        }
    }

    #[test]
    fn the_text_on_drawn_art_reads_in_every_hue_and_in_both_modes() {
        let tints = hues().map(Tint::of_hue).chain([Tint::GREY]);
        for (tint, mode) in tints.flat_map(|tint| MODES.map(|mode| (tint, mode))) {
            for tone in [DrawnTone::card(mode), DrawnTone::banner(mode)] {
                let ground = tone.of(tint);
                let faint = Color::WHITE.with_alpha(FAINTEST_TEXT).over(ground);
                let ratios = [Color::WHITE, faint].map(|ink| contrast(ink, ground));
                let reads = ratios[0] >= TEXT && ratios[1] >= FAINT;
                assert!(reads, "{tint:?} {mode:?}: {ratios:?}");
            }
        }
    }
}
