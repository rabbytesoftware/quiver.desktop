use std::time::{Duration, Instant};

use quiver_theme::Tint;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::Glide;
use crate::motion::pace::Pace;

const TURN: Pace = Pace {
    span: Duration::from_millis(300),
    curve: Easing::Bezier(CubicBezier::new(0.3, 0.7, 0.2, 1.0)),
};
const START: f32 = 0.0;
const END: f32 = 1.0;

#[derive(Debug, Clone, Copy)]
pub struct TintGlide {
    from: Tint,
    to: Tint,
    progress: Glide,
}

impl TintGlide {
    pub fn resting(tint: Tint) -> Self {
        Self {
            from: tint,
            to: tint,
            progress: Glide::resting(END),
        }
    }

    pub fn turn_to(
        &mut self,
        tint: Tint,
        now: Instant,
    ) {
        if self.to == tint {
            return;
        }
        self.from = self.tint(now);
        self.to = tint;
        self.progress = Glide::resting(START);
        self.progress.go_to(END, TURN, now);
    }

    pub fn tint(
        &self,
        now: Instant,
    ) -> Tint {
        self.from.turned_toward(self.to, self.progress.value(now))
    }

    pub fn is_turning(
        &self,
        now: Instant,
    ) -> bool {
        self.progress.is_running(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colour_turns_for_three_tenths_of_a_second_and_rests_on_the_new_one() {
        let start = Instant::now();
        let (red, violet) = (Tint::of_hue(20.0), Tint::of_hue(320.0));
        let mut glide = TintGlide::resting(red);
        assert!(!glide.is_turning(start));
        glide.turn_to(violet, start);
        let half = glide.tint(start + TURN.span / 2).hue();
        assert!(!(20.0..320.0).contains(&half), "the short way: {half}");
        assert!(glide.is_turning(start + TURN.span / 2));
        assert_eq!(glide.tint(start + TURN.span), violet);
        assert!(!glide.is_turning(start + TURN.span));
    }

    #[test]
    fn a_new_colour_on_the_way_starts_from_the_one_shown() {
        let start = Instant::now();
        let halfway = start + TURN.span / 2;
        let mut glide = TintGlide::resting(Tint::of_hue(20.0));
        glide.turn_to(Tint::of_hue(100.0), start);
        let shown = glide.tint(halfway);
        glide.turn_to(Tint::of_hue(200.0), halfway);
        assert_eq!(glide.tint(halfway).hue(), shown.hue());
    }
}
