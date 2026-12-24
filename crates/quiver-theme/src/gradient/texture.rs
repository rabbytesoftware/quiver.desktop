mod error;
mod texture_kind;
mod tile;
mod turn;

pub use error::Error;
pub use texture_kind::TextureKind;
pub use tile::Tile;
pub use turn::Turn;

use serde::{Deserialize, Serialize};

use crate::gradient::rgb::byte;

const NOTCHES: f64 = 16.0;
const NOTCH_COUNT: u8 = 16;
const DEFAULT_STEP: u8 = 10;
const FULL_TURN: f64 = 360.0;
const QUARTER_TURN: f64 = 90.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Texture {
    kind: TextureKind,
    step: u8,
}

impl Texture {
    pub fn kind(self) -> TextureKind {
        self.kind
    }

    pub fn value(self) -> f64 {
        f64::from(self.step) / NOTCHES
    }

    pub fn opacity(self) -> f64 {
        self.value() * self.kind.alpha()
    }

    pub fn cycle(
        &mut self,
        turn: Turn,
    ) {
        let offset = match turn {
            Turn::Next => 1,
            Turn::Previous => TextureKind::ALL.len() - 1,
        };
        let mut kinds = TextureKind::ALL.into_iter().cycle();
        let next = kinds
            .by_ref()
            .skip_while(|kind| *kind != self.kind)
            .nth(offset);
        self.kind = next.unwrap_or_default();
        self.step = match (self.kind, self.step) {
            (TextureKind::None, _) => 0,
            (_, 0) => DEFAULT_STEP,
            (_, step) => step,
        };
    }

    pub fn turn_to(
        &mut self,
        dx: f64,
        dy: f64,
    ) {
        let degrees = (dy.atan2(dx).to_degrees() + QUARTER_TURN).rem_euclid(FULL_TURN);
        self.step = byte(degrees / FULL_TURN * NOTCHES) % NOTCH_COUNT;
        self.show_the_step();
    }

    pub fn turn_a_notch(
        &mut self,
        turn: Turn,
    ) {
        self.step = match turn {
            Turn::Next => (self.step + 1).min(NOTCH_COUNT - 1),
            Turn::Previous => self.step.saturating_sub(1),
        };
        self.show_the_step();
    }

    fn show_the_step(&mut self) {
        if self.step > 0 && self.kind == TextureKind::None {
            self.kind = TextureKind::Grain;
        }
    }

    #[must_use]
    pub(crate) fn sanitized(mut self) -> Self {
        self.step = self.step.min(NOTCH_COUNT - 1);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Notch = ((f64, f64), f64);
    type Revived = ((f64, f64), TextureKind);

    fn texture(
        kind: TextureKind,
        step: u8,
    ) -> Texture {
        Texture { kind, step }
    }

    #[test]
    fn turning_the_knob_snaps_to_sixteen_notches() {
        const CASES: &[Notch] = &[
            ((1.0, 0.0), 4.0),
            ((0.0, -1.0), 0.0),
            ((0.0, 1.0), 8.0),
            ((-1.0, 0.0), 12.0),
            ((-0.001, -1.0), 0.0),
            ((1.0, -1.0), 2.0),
            ((-1.0, 1.0), 10.0),
            ((0.0, 0.0), 4.0),
        ];
        for &((dx, dy), notch) in CASES {
            let mut turned = Texture::default();
            turned.turn_to(dx, dy);
            assert!(
                (turned.value() * 16.0 - notch).abs() < 1e-9,
                "({dx}, {dy}): {turned:?}"
            );
        }
    }

    #[test]
    fn turning_up_from_no_texture_brings_back_grain() {
        const CASES: &[Revived] = &[
            ((1.0, 0.0), TextureKind::Grain),
            ((0.0, -1.0), TextureKind::None),
        ];
        for &((dx, dy), kind) in CASES {
            let mut turned = texture(TextureKind::None, 0);
            turned.turn_to(dx, dy);
            assert_eq!(turned.kind(), kind, "({dx}, {dy})");
        }
    }

    #[test]
    fn a_notch_stops_at_both_ends_and_brings_back_grain() {
        use TextureKind::{Grain, None, Sand};
        for ((kind, step), turn, (after, reached)) in [
            ((Sand, 3), Turn::Next, (Sand, 4)),
            ((Sand, 3), Turn::Previous, (Sand, 2)),
            ((Sand, 15), Turn::Next, (Sand, 15)),
            ((Sand, 0), Turn::Previous, (Sand, 0)),
            ((None, 0), Turn::Next, (Grain, 1)),
        ] {
            let mut turned = texture(kind, step);
            turned.turn_a_notch(turn);
            assert_eq!(turned, texture(after, reached), "{kind:?} {step} {turn:?}");
        }
    }

    #[test]
    fn cycling_steps_through_the_textures() {
        use TextureKind::{Denim, Grain, None, Sand, Tweed};
        type Case = ((TextureKind, u8), Turn, (TextureKind, u8));
        const CASES: &[Case] = &[
            ((Grain, 0), Turn::Next, (Sand, 10)),
            ((Sand, 3), Turn::Next, (Denim, 3)),
            ((Tweed, 10), Turn::Next, (None, 0)),
            ((None, 0), Turn::Next, (Grain, 10)),
            ((None, 0), Turn::Previous, (Tweed, 10)),
            ((Grain, 3), Turn::Previous, (None, 0)),
        ];
        for &((from, step), turn, (kind, after)) in CASES {
            let mut cycled = texture(from, step);
            cycled.cycle(turn);
            assert_eq!(cycled, texture(kind, after), "{from:?} {step} {turn:?}");
        }
    }

    #[test]
    fn the_opacity_is_the_notch_times_the_texture_alpha() {
        let sand = texture(TextureKind::Sand, 8);
        assert!((sand.opacity() - 0.15).abs() < 1e-9, "{sand:?}");
        assert_eq!(sand.sanitized(), sand, "in range");
        assert_eq!(
            texture(TextureKind::Sand, 16).sanitized(),
            texture(TextureKind::Sand, 15),
            "clamped"
        );
    }
}
