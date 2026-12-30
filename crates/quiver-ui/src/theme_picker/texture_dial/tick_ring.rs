use std::time::Duration;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::Glide;
use crate::motion::moment::Moment;
use crate::motion::pace::Pace;

pub(super) const COUNT: usize = 16;
const TICKS: u8 = 16;
const TOP_OFFSET: u8 = 4;
const DIMMED: f32 = 0.4;
const FADE: Pace = Pace {
    span: Duration::from_millis(200),
    curve: Easing::Bezier(CubicBezier::EASE),
};

#[derive(Debug)]
pub(super) struct TickRing {
    shown: [Glide; COUNT],
}

impl TickRing {
    pub(super) fn resting(value: f64) -> Self {
        let shown = std::array::from_fn(|index| {
            let index = u8::try_from(index).unwrap_or(TICKS);
            Glide::resting(opacity_of(index, value))
        });
        Self { shown }
    }

    pub(super) fn follow(
        &mut self,
        value: f64,
        now: Moment,
    ) {
        for (index, glide) in (0..TICKS).zip(&mut self.shown) {
            glide.go_to(opacity_of(index, value), FADE, now);
        }
    }

    pub(super) fn shown(
        &self,
        now: Moment,
    ) -> [f32; COUNT] {
        self.shown.map(|glide| glide.value(now))
    }

    pub(super) fn is_running(
        &self,
        now: Moment,
    ) -> bool {
        self.shown.iter().any(|glide| glide.is_running(now))
    }
}

fn opacity_of(
    index: u8,
    value: f64,
) -> f32 {
    let from_top = (index + TOP_OFFSET) % TICKS;
    let lit = f64::from(from_top) / f64::from(TICKS) <= value;
    if lit {
        return 1.0;
    }
    DIMMED
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;

    #[test]
    fn the_ticks_light_clockwise_from_the_top() {
        const CASES: &[(f64, &[usize])] = &[
            (0.0, &[12]),
            (0.25, &[12, 13, 14, 15, 0]),
            (0.125, &[12, 13, 14]),
        ];
        let now = Moment::when(Instant::now(), WantedMotion::Full);
        for &(value, lit) in CASES {
            let shown = TickRing::resting(value).shown(now);
            let found: Vec<usize> = (0..16).filter(|&index| shown[index] > 0.9).collect();
            let mut wanted = lit.to_vec();
            wanted.sort_unstable();
            assert_eq!(found, wanted, "{value}");
        }
    }

    #[test]
    fn a_tick_fades_over_200_ms() {
        let now = Instant::now();
        let [start, later] =
            [now, now + FADE.span].map(|now| Moment::when(now, WantedMotion::Full));
        let mut ring = TickRing::resting(0.0);
        ring.follow(0.5, start);
        assert!(ring.is_running(start), "fading");
        assert!(!ring.is_running(later), "done");
        assert!((ring.shown(later)[0] - 1.0).abs() < 1e-6, "lit");
    }
}
