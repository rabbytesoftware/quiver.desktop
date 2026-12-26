use std::time::Duration;

use super::{HostSlide, SwipeStep, WheelPhase, WheelSample};

const TRAVEL: f64 = 240.0;
const COMMITS_PAST: f64 = 0.4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostSwipe {
    last_at: Option<Duration>,
    travelled: f64,
    waits_for_lift: bool,
    is_spent: bool,
}

impl HostSwipe {
    pub fn is_under_way(&self) -> bool {
        self.travelled != 0.0
    }

    pub fn feed(
        &mut self,
        sample: WheelSample,
        current: usize,
        hosts: usize,
    ) -> SwipeStep {
        if self.starts_with(&sample) {
            *self = Self {
                waits_for_lift: sample.phase == WheelPhase::Began,
                ..Self::default()
            };
        }
        self.last_at = Some(sample.at);
        if sample.phase == WheelPhase::Ended {
            self.waits_for_lift = false;
            return self.let_go(current, hosts);
        }
        if self.is_spent {
            return SwipeStep::Rest;
        }
        self.travelled -= sample.right;
        let Some(slide) = self.slide(current, hosts) else {
            self.travelled = 0.0;
            return SwipeStep::SpringBack;
        };
        SwipeStep::Follow(slide)
    }

    pub fn rested(
        &mut self,
        current: usize,
        hosts: usize,
    ) -> SwipeStep {
        if self.waits_for_lift {
            return SwipeStep::Rest;
        }
        self.let_go(current, hosts)
    }

    fn starts_with(
        &self,
        sample: &WheelSample,
    ) -> bool {
        match self.waits_for_lift {
            true => sample.phase == WheelPhase::Began,
            false => sample.starts_after(self.last_at),
        }
    }

    fn let_go(
        &mut self,
        current: usize,
        hosts: usize,
    ) -> SwipeStep {
        if !self.is_under_way() {
            return SwipeStep::Rest;
        }
        let slide = self.slide(current, hosts);
        self.travelled = 0.0;
        self.is_spent = true;
        match slide.filter(|slide| slide.progress > COMMITS_PAST) {
            Some(slide) => SwipeStep::GoTo(slide),
            None => SwipeStep::SpringBack,
        }
    }

    fn slide(
        &self,
        current: usize,
        hosts: usize,
    ) -> Option<HostSlide> {
        let to = match self.travelled {
            travelled if travelled > 0.0 => current.checked_add(1),
            travelled if travelled < 0.0 => current.checked_sub(1),
            _ => None,
        };
        to.filter(|to| *to < hosts).map(|to| HostSlide {
            from: current,
            to,
            progress: (self.travelled.abs() / TRAVEL).min(1.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(
        right: f64,
        phase: WheelPhase,
        at: u64,
    ) -> WheelSample {
        WheelSample {
            right,
            down: 0.0,
            phase,
            at: Duration::from_millis(at),
        }
    }

    fn moved(
        right: f64,
        at: u64,
    ) -> WheelSample {
        sample(right, WheelPhase::Moved, at)
    }

    fn slide(
        to: usize,
        progress: f64,
    ) -> HostSlide {
        HostSlide {
            from: 1,
            to,
            progress,
        }
    }

    #[test]
    fn the_next_host_follows_the_fingers() {
        let mut swipe = HostSwipe::default();
        let steps = [(-60.0, 0), (120.0, 16), (900.0, 32)]
            .map(|(right, at)| swipe.feed(moved(right, at), 1, 3));
        assert_eq!(
            steps,
            [slide(2, 0.25), slide(0, 0.25), slide(0, 1.0)].map(SwipeStep::Follow)
        );
    }

    #[test]
    fn there_is_nothing_past_the_first_and_the_last_host() {
        for (right, current) in [(50.0, 0), (-50.0, 2)] {
            let mut swipe = HostSwipe::default();
            let step = swipe.feed(moved(right, 0), current, 3);
            assert_eq!((step, swipe.is_under_way()), (SwipeStep::SpringBack, false));
        }
    }

    #[test]
    fn letting_go_changes_host_only_past_two_fifths() {
        for (right, expected) in [
            (-96.0, SwipeStep::SpringBack),
            (-120.0, SwipeStep::GoTo(slide(2, 0.5))),
        ] {
            let mut swipe = HostSwipe::default();
            swipe.feed(sample(0.0, WheelPhase::Began, 0), 1, 3);
            swipe.feed(moved(right, 16), 1, 3);
            assert_eq!(swipe.rested(1, 3), SwipeStep::Rest, "the fingers are down");
            let lifted = sample(0.0, WheelPhase::Ended, 32);
            assert_eq!(swipe.feed(lifted, 1, 3), expected, "{right}");
            let momentum = swipe.feed(moved(-500.0, 48), 1, 3);
            assert_eq!(momentum, SwipeStep::Rest);
            let next = swipe.feed(moved(-60.0, 400), 1, 3);
            assert_eq!(next, SwipeStep::Follow(slide(2, 0.25)));
        }
    }

    #[test]
    fn a_wheel_without_phases_lets_go_when_it_rests() {
        let mut swipe = HostSwipe::default();
        swipe.feed(moved(-120.0, 0), 1, 3);
        assert_eq!(swipe.rested(1, 3), SwipeStep::GoTo(slide(2, 0.5)));
        assert_eq!(swipe.rested(1, 3), SwipeStep::Rest);
    }

    #[test]
    fn fingers_that_pause_keep_what_they_travelled() {
        let mut swipe = HostSwipe::default();
        swipe.feed(sample(0.0, WheelPhase::Began, 0), 1, 3);
        swipe.feed(moved(-60.0, 16), 1, 3);
        let after = swipe.feed(moved(-60.0, 2000), 1, 3);
        assert_eq!(after, SwipeStep::Follow(slide(2, 0.5)));
    }
}
