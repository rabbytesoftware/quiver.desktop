use crate::backing::resting_pane_alpha;
use crate::color::{Color, Oklch};
use crate::gradient::Backing;
use crate::signals::Signals;
use crate::tokens::{Mode, Tokens};

const FULL_CHROMA: f32 = 0.15;
const CONSOLE_WASH: f32 = 0.035;
const TURN: f32 = 360.0;
const HALF_TURN: f32 = 180.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tint {
    hue: f32,
    strength: f32,
}

#[derive(Debug, Clone, Copy)]
struct Lightness {
    accent: f32,
    block: f32,
}

impl Tint {
    pub const GREY: Tint = Tint {
        hue: 250.0,
        strength: 0.0,
    };

    pub const UNFOCUSED: Tint = Tint {
        hue: 145.0,
        strength: 1.0,
    };

    pub fn of(color: Color) -> Self {
        let measured = Oklch::of(color);
        Self {
            hue: measured.h,
            strength: (measured.c / FULL_CHROMA).min(1.0),
        }
    }

    pub fn of_hue(hue: f32) -> Self {
        Self { hue, strength: 1.0 }
    }

    #[must_use]
    pub fn drained(self) -> Self {
        Self {
            strength: 0.0,
            ..self
        }
    }

    pub fn hue(self) -> f32 {
        self.hue
    }

    pub fn strength(self) -> f32 {
        self.strength
    }

    pub fn is_grey(self) -> bool {
        self.strength <= 0.0
    }

    #[must_use]
    pub fn turned_toward(
        self,
        to: Self,
        progress: f32,
    ) -> Self {
        let shortest = (to.hue - self.hue + TURN + HALF_TURN).rem_euclid(TURN) - HALF_TURN;
        Self {
            hue: (self.hue + shortest * progress).rem_euclid(TURN),
            strength: to.strength,
        }
    }

    pub fn tokens(
        self,
        mode: Mode,
        backing: Backing,
    ) -> Tokens {
        let lightness = match mode {
            Mode::Light => Lightness {
                accent: 0.5,
                block: 0.5,
            },
            Mode::Dark => Lightness {
                accent: 0.78,
                block: 0.4,
            },
        };
        self.lit(mode, backing, lightness)
    }

    pub(crate) fn neutral_tokens(
        mode: Mode,
        backing: Backing,
    ) -> Tokens {
        let lightness = match mode {
            Mode::Light => Lightness {
                accent: 0.22,
                block: 0.22,
            },
            Mode::Dark => Lightness {
                accent: 0.93,
                block: 0.3,
            },
        };
        Self::GREY.lit(mode, backing, lightness)
    }

    fn lit(
        self,
        mode: Mode,
        backing: Backing,
        lightness: Lightness,
    ) -> Tokens {
        let solid = match mode {
            Mode::Light => self.light(lightness),
            Mode::Dark => self.dark(lightness),
        };
        solid.with_pane_alpha(mode, resting_pane_alpha(mode, backing))
    }

    fn at(
        self,
        lightness: f32,
        chroma: f32,
    ) -> Color {
        Oklch::new(lightness, chroma * self.strength, self.hue).to_color()
    }

    fn light(
        self,
        lightness: Lightness,
    ) -> Tokens {
        let (foreground, pane) = (self.at(0.2, 0.03), self.at(0.986, 0.007));
        let muted_foreground = self.at(0.45, 0.03);
        let (line, soft) = (foreground.with_alpha(0.14), foreground.with_alpha(0.06));
        let soft_strong = foreground.with_alpha(0.11);
        let ground = self.at(0.925, 0.034);
        Tokens {
            ground,
            pane,
            solid: pane,
            card: self.at(1.0, 0.003),
            foreground,
            muted_foreground,
            line,
            soft,
            soft_strong,
            tint: self.at(lightness.accent, 0.17),
            tint_foreground: Color::WHITE,
            block: self.at(lightness.block, 0.15),
            block_deep: self.at(lightness.block - 0.08, 0.14),
            on_white: self.at(0.2, 0.03),
            console: foreground.with_alpha(CONSOLE_WASH).over(pane),
            signals: Signals::of(Mode::Light),
            sidebar_foreground: foreground,
            sidebar_muted_foreground: muted_foreground,
            sidebar_line: line,
            sidebar_soft: soft,
            sidebar_soft_strong: soft_strong,
            sidebar_selected: pane,
            sidebar_selected_foreground: foreground,
            sidebar_selected_muted_foreground: muted_foreground,
            sidebar_tab: pane,
            sidebar_tab_foreground: foreground,
            drop_line: foreground,
        }
    }

    fn dark(
        self,
        lightness: Lightness,
    ) -> Tokens {
        let (foreground, pane) = (self.at(0.95, 0.01), self.at(0.205, 0.024));
        let muted_foreground = self.at(0.74, 0.03);
        let washed = Oklch::new(0.95, 0.01, self.hue).to_color();
        let (line, soft) = (washed.with_alpha(0.14), washed.with_alpha(0.06));
        let soft_strong = washed.with_alpha(0.11);
        Tokens {
            ground: self.at(0.15, 0.03),
            pane,
            solid: pane,
            card: self.at(0.25, 0.028),
            foreground,
            muted_foreground,
            line,
            soft,
            soft_strong,
            tint: self.at(lightness.accent, 0.14),
            tint_foreground: self.at(0.17, 0.03),
            block: self.at(lightness.block, 0.11),
            block_deep: self.at(lightness.block - 0.07, 0.1),
            on_white: self.at(0.2, 0.03),
            console: foreground.with_alpha(CONSOLE_WASH).over(pane),
            signals: Signals::of(Mode::Dark),
            sidebar_foreground: foreground,
            sidebar_muted_foreground: muted_foreground,
            sidebar_line: line,
            sidebar_soft: soft,
            sidebar_soft_strong: soft_strong,
            sidebar_selected: pane,
            sidebar_selected_foreground: foreground,
            sidebar_selected_muted_foreground: muted_foreground,
            sidebar_tab: foreground.with_alpha(0.17),
            sidebar_tab_foreground: foreground,
            drop_line: foreground,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;

    const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
    const TEXT: f32 = 4.5;
    const ON_THE_GROUND: f32 = 4.1;

    fn assert_reads(
        tokens: &Tokens,
        context: &str,
    ) {
        for ground in [tokens.pane, tokens.card, tokens.ground] {
            for ink in [
                tokens.foreground,
                tokens.muted_foreground,
                tokens.signals.destructive,
            ] {
                let ratio = contrast(ink, ground);
                assert!(
                    ratio >= ON_THE_GROUND,
                    "{context}: {ratio} {ink:?} {ground:?}"
                );
            }
        }
        let on_tint = contrast(tokens.tint_foreground, tokens.tint);
        assert!(on_tint >= TEXT, "{context}: {on_tint} on the tint");
    }

    #[test]
    fn a_colour_gives_its_hue_and_a_strength_from_its_own_chroma() {
        const CASES: &[([u8; 3], f32, f32)] = &[
            ([33, 3, 63], 300.0, 0.69),
            ([29, 100, 237], 262.0, 1.0),
            ([67, 11, 12], 25.0, 0.56),
        ];
        for &(bytes, hue, strength) in CASES {
            let tint = Tint::of(Color::from_bytes(bytes));
            assert!((tint.hue() - hue).abs() < 1.0, "{bytes:?}: {tint:?}");
            assert!((tint.strength() - strength).abs() < 0.02, "{tint:?}");
        }
    }

    #[test]
    fn text_reads_in_every_hue_and_in_both_modes() {
        for hue in (0..36_u8).map(|step| f32::from(step) * 10.0) {
            for mode in MODES {
                let tint = Tint { hue, strength: 1.0 };
                assert_reads(
                    &tint.tokens(mode, Backing::Opaque),
                    &format!("{hue} {mode:?}"),
                );
            }
        }
        for mode in MODES {
            assert_reads(&Tint::GREY.tokens(mode, Backing::Opaque), "grey");
            assert_reads(&Tint::neutral_tokens(mode, Backing::Opaque), "neutral");
        }
    }

    #[test]
    fn a_grey_tint_leaves_no_colour_in_the_window() {
        let tokens = Tint::GREY.tokens(Mode::Light, Backing::Opaque);
        for color in [tokens.ground, tokens.pane, tokens.tint, tokens.block] {
            assert!(Oklch::of(color).c < 0.001, "{color:?}");
        }
    }

    #[test]
    fn the_hue_turns_the_short_way_round() {
        let (red, violet) = (
            Tint {
                hue: 10.0,
                strength: 1.0,
            },
            Tint {
                hue: 330.0,
                strength: 0.5,
            },
        );
        let half = red.turned_toward(violet, 0.5);
        assert!((half.hue() - 350.0).abs() < 0.01, "{half:?}");
        assert_eq!(red.turned_toward(violet, 1.0), violet);
    }
}
