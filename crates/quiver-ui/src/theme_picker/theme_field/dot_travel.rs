use crate::motion::glide::Glide;
use crate::motion::moment::Moment;
use crate::motion::pace::Pace;
use quiver_theme::gradient::ColorDot;

use crate::theme_picker::look::narrow;

const PACE: Pace = Pace::spring(400);

#[derive(Debug)]
pub(super) struct DotTravel {
    places: Vec<[Glide; 2]>,
}

impl DotTravel {
    pub(super) fn resting(dots: &[ColorDot]) -> Self {
        Self {
            places: dots.iter().map(|&dot| resting(dot)).collect(),
        }
    }

    pub(super) fn follow(
        &mut self,
        dots: &[ColorDot],
        now: Moment,
    ) {
        self.retarget(dots, |glide, to| glide.go_to(to, PACE, now));
    }

    pub(super) fn pin(
        &mut self,
        dots: &[ColorDot],
    ) {
        self.retarget(dots, |glide, to| *glide = Glide::resting(to));
    }

    pub(super) fn lift_primary(&mut self) {
        let lifted = self.places.len().min(1);
        self.places.drain(..lifted);
    }

    pub(super) fn shown(
        &self,
        now: Moment,
    ) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.places
            .iter()
            .map(move |place| place.each_ref().map(|glide| glide.value(now)))
    }

    pub(super) fn is_running(
        &self,
        now: Moment,
    ) -> bool {
        let mut glides = self.places.iter().flatten();
        glides.any(|glide| glide.is_running(now))
    }

    fn retarget(
        &mut self,
        dots: &[ColorDot],
        send: impl Fn(&mut Glide, f32),
    ) {
        self.places.truncate(dots.len());
        let targets = dots.iter().flat_map(|&dot| target(dot));
        let glides = self.places.iter_mut().flatten();
        glides.zip(targets).for_each(|(glide, to)| send(glide, to));
        let known = self.places.len();
        let born = dots.iter().skip(known).map(|&dot| resting(dot));
        self.places.extend(born);
    }
}

fn target(dot: ColorDot) -> [f32; 2] {
    let at = dot.at();
    [at.x(), at.y()].map(narrow)
}

fn resting(dot: ColorDot) -> [Glide; 2] {
    target(dot).map(Glide::resting)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use quiver_theme::gradient::{Point, SpaceTheme};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;

    type Case = (
        &'static str,
        fn(&mut DotTravel, &[ColorDot], Moment),
        u64,
        [f32; 2],
    );

    const CASES: &[Case] = &[
        (
            "sets off from where it was",
            DotTravel::follow,
            0,
            [300.0, 171.0],
        ),
        (
            "part way on the spring",
            DotTravel::follow,
            200,
            [105.8, 171.0],
        ),
        (
            "arrives after 400 ms",
            DotTravel::follow,
            400,
            [100.0, 171.0],
        ),
        ("a pinned dot is there at once", pinned, 0, [100.0, 171.0]),
    ];

    fn pinned(
        travel: &mut DotTravel,
        dots: &[ColorDot],
        _: Moment,
    ) {
        travel.pin(dots);
    }

    fn dots_at(
        x: f64,
        count: usize,
    ) -> Vec<ColorDot> {
        let mut theme = SpaceTheme::default();
        theme.field_mut().place(Point::new(x, 171.0));
        (1..count).for_each(|_| theme.field_mut().add());
        theme.field().dots().to_vec()
    }

    #[test]
    fn a_moved_dot_springs_unless_pinned() {
        let start = Instant::now();
        for &(name, send, millis, [x, y]) in CASES {
            let mut travel = DotTravel::resting(&dots_at(300.0, 1));
            let at = |millis| {
                let after = Duration::from_millis(millis);
                Moment::when(start + after, WantedMotion::Full)
            };
            send(&mut travel, &dots_at(100.0, 1), at(0));
            let later = at(millis);
            let shown: Vec<_> = travel.shown(later).collect();
            let near = shown
                .iter()
                .all(|at| (at[0] - x).abs() < 0.5 && (at[1] - y).abs() < 0.5);
            assert!(near && shown.len() == 1, "{name}: {shown:?}");
        }
    }

    #[test]
    fn a_new_dot_is_born_in_place_and_a_lifted_primary_takes_its_own() {
        let now = Moment::when(Instant::now(), WantedMotion::Full);
        let mut travel = DotTravel::resting(&dots_at(300.0, 1));
        travel.follow(&dots_at(300.0, 2), now);
        let shown: Vec<_> = travel.shown(now).collect();
        assert_eq!(shown, [[300.0, 171.0], [42.0, 171.0]], "born");
        assert!(!travel.is_running(now), "nothing travels");
        travel.lift_primary();
        let left: Vec<_> = travel.shown(now).collect();
        assert_eq!(left, [[42.0, 171.0]], "lifted");
        travel.follow(&[], now);
        travel.lift_primary();
        assert_eq!(travel.shown(now).count(), 0, "none");
    }
}
