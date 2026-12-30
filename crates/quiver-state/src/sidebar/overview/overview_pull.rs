use std::time::Duration;

use crate::settings::RemoteControl;

use super::{ListRest, Overview, PullStep, WheelPhase, WheelSample};

const TRAVEL: f64 = 190.0;
const DIP_SHARE: f64 = 0.22;
const DEEPEST_DIP: f64 = 34.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OverviewPull {
    last_at: Option<Duration>,
    travelled: f64,
    armed: bool,
}

impl OverviewPull {
    pub fn feed(
        &mut self,
        sample: WheelSample,
        list: ListRest,
        overview: Overview,
        remote: RemoteControl,
    ) -> PullStep {
        if !remote.is_on() {
            return PullStep::Rest;
        }
        if sample.starts_after(self.last_at) {
            self.travelled = 0.0;
            self.armed = match overview {
                Overview::Closed => list.is_at_top(),
                Overview::Open => list.is_at_end(),
            };
        }
        self.last_at = Some(sample.at);
        if sample.phase == WheelPhase::Ended {
            self.disarm();
        }
        if !self.armed {
            return PullStep::Rest;
        }
        self.travel(sample.down, overview)
    }

    pub fn rested(&mut self) {
        self.travelled = 0.0;
    }

    fn travel(
        &mut self,
        down: f64,
        overview: Overview,
    ) -> PullStep {
        let forward = match overview {
            Overview::Closed => down,
            Overview::Open => -down,
        };
        if forward <= 0.0 {
            self.travelled = 0.0;
            return PullStep::Rest;
        }
        self.travelled += forward;
        if self.travelled < TRAVEL {
            return self.partway(overview);
        }
        self.disarm();
        match overview {
            Overview::Closed => PullStep::Open,
            Overview::Open => PullStep::Close,
        }
    }

    fn partway(
        &self,
        overview: Overview,
    ) -> PullStep {
        match overview {
            Overview::Closed => PullStep::Dip((self.travelled * DIP_SHARE).min(DEEPEST_DIP)),
            Overview::Open => PullStep::Rest,
        }
    }

    fn disarm(&mut self) {
        self.travelled = 0.0;
        self.armed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT_TOP: ListRest = ListRest {
        scrolled: 0.0,
        viewport: 500.0,
        content: 900.0,
    };
    const AT_END: ListRest = ListRest {
        scrolled: 380.0,
        ..AT_TOP
    };
    const BETWEEN: ListRest = ListRest {
        scrolled: 100.0,
        ..AT_TOP
    };

    fn sample(
        down: f64,
        at: u64,
    ) -> WheelSample {
        WheelSample {
            right: 0.0,
            down,
            phase: WheelPhase::Moved,
            at: Duration::from_millis(at),
        }
    }

    fn feed_all(
        samples: &[(WheelSample, ListRest)],
        overview: Overview,
    ) -> Vec<PullStep> {
        let mut pull = OverviewPull::default();
        samples
            .iter()
            .map(|(sample, list)| pull.feed(*sample, *list, overview, RemoteControl::On))
            .collect()
    }

    #[test]
    fn a_long_pull_from_the_top_opens_once() {
        let steps = feed_all(
            &[
                (sample(100.0, 0), AT_TOP),
                (sample(89.0, 16), AT_TOP),
                (sample(1.0, 32), AT_TOP),
                (sample(500.0, 48), AT_TOP),
            ],
            Overview::Closed,
        );
        assert_eq!(
            steps,
            [
                PullStep::Dip(22.0),
                PullStep::Dip(34.0),
                PullStep::Open,
                PullStep::Rest,
            ]
        );
    }

    #[test]
    fn a_pull_that_rests_starts_over() {
        let mut pull = OverviewPull::default();
        let feed = |pull: &mut OverviewPull, at| {
            pull.feed(
                sample(100.0, at),
                AT_TOP,
                Overview::Closed,
                RemoteControl::On,
            )
        };
        feed(&mut pull, 0);
        pull.rested();
        assert_eq!(feed(&mut pull, 200), PullStep::Dip(22.0));
    }

    #[test]
    fn a_pull_does_nothing_without_remote_control() {
        let mut pull = OverviewPull::default();
        let step = pull.feed(
            sample(500.0, 0),
            AT_TOP,
            Overview::Closed,
            RemoteControl::Off,
        );
        assert_eq!((step, pull), (PullStep::Rest, OverviewPull::default()));
    }

    #[test]
    fn a_pull_that_started_away_from_the_top_does_nothing_when_it_gets_there() {
        let steps = feed_all(
            &[(sample(100.0, 0), BETWEEN), (sample(500.0, 16), AT_TOP)],
            Overview::Closed,
        );
        assert_eq!(steps, [PullStep::Rest, PullStep::Rest]);
    }

    #[test]
    fn a_pause_starts_a_new_gesture() {
        for (at, expected) in [(280, PullStep::Rest), (281, PullStep::Open)] {
            let steps = feed_all(
                &[(sample(100.0, 0), BETWEEN), (sample(500.0, at), AT_TOP)],
                Overview::Closed,
            );
            assert_eq!(steps[1], expected, "after {at} ms");
        }
    }

    #[test]
    fn turning_back_starts_the_count_again() {
        let steps = feed_all(
            &[
                (sample(150.0, 0), AT_TOP),
                (sample(-1.0, 16), AT_TOP),
                (sample(100.0, 32), AT_TOP),
            ],
            Overview::Closed,
        );
        assert_eq!(
            steps,
            [PullStep::Dip(33.0), PullStep::Rest, PullStep::Dip(22.0)]
        );
    }

    #[test]
    fn what_follows_the_end_of_a_gesture_is_inertia() {
        let ended = WheelSample {
            phase: WheelPhase::Ended,
            ..sample(0.0, 16)
        };
        let began = WheelSample {
            phase: WheelPhase::Began,
            ..sample(200.0, 48)
        };
        let steps = feed_all(
            &[
                (sample(100.0, 0), AT_TOP),
                (ended, AT_TOP),
                (sample(500.0, 32), AT_TOP),
                (began, AT_TOP),
            ],
            Overview::Closed,
        );
        assert_eq!(
            steps,
            [
                PullStep::Dip(22.0),
                PullStep::Rest,
                PullStep::Rest,
                PullStep::Open,
            ]
        );
    }

    #[test]
    fn a_push_past_the_end_closes_an_open_overview() {
        for (list, expected) in [(AT_END, PullStep::Close), (BETWEEN, PullStep::Rest)] {
            let steps = feed_all(
                &[(sample(-100.0, 0), list), (sample(-90.0, 16), list)],
                Overview::Open,
            );
            assert_eq!(steps, [PullStep::Rest, expected], "{list:?}");
        }
    }
}
