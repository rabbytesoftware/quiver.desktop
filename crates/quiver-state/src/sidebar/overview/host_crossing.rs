use super::{CrossingSlide, CrossingStage, HostAsk, SwitchAnswer};
use crate::domain::ConnectionStatus;
use crate::remote::ConnectionOutcome;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostCrossing {
    on: String,
    asked: Option<HostAsk>,
    asks: u64,
    slide: Option<CrossingSlide>,
}

impl HostCrossing {
    pub fn on(host: &str) -> Self {
        Self {
            on: host.to_owned(),
            ..Self::default()
        }
    }

    pub fn shown(&self) -> &str {
        self.asked.as_ref().map_or(&self.on, |ask| &ask.host)
    }

    pub fn host_and_status<'a>(
        &'a self,
        active: &'a str,
        status: ConnectionStatus,
    ) -> (&'a str, ConnectionStatus) {
        match self.is_under_way() {
            true => (self.shown(), ConnectionStatus::Starting),
            false => (active, status),
        }
    }

    pub fn is_under_way(&self) -> bool {
        self.asked.is_some()
    }

    pub fn slide(&self) -> Option<&CrossingSlide> {
        self.slide.as_ref()
    }

    #[must_use]
    pub fn chosen(
        &mut self,
        host: &str,
        status: ConnectionStatus,
    ) -> Option<HostAsk> {
        if self.shown() == host {
            return self.tried_again(status);
        }
        self.slide_to(host);
        self.ask(host)
    }

    fn tried_again(
        &mut self,
        status: ConnectionStatus,
    ) -> Option<HostAsk> {
        if self.is_under_way() || status != ConnectionStatus::Disconnected {
            return None;
        }
        self.ask(&self.on.clone())
    }

    fn ask(
        &mut self,
        host: &str,
    ) -> Option<HostAsk> {
        self.asks += 1;
        self.asked = Some(HostAsk {
            host: host.to_owned(),
            number: self.asks,
        });
        self.asked.clone()
    }

    pub fn held(
        &mut self,
        host: &str,
        progress: f64,
    ) {
        if self.is_sliding() || self.shown() == host {
            return;
        }
        self.slide = Some(CrossingSlide {
            stage: CrossingStage::Held(progress),
            ..CrossingSlide::going(self.shown(), host)
        });
    }

    pub fn let_go(&mut self) {
        if self.is_sliding() {
            return;
        }
        if let Some(slide) = &mut self.slide {
            slide.stage = CrossingStage::Returning;
        }
    }

    pub fn slid(&mut self) {
        if self.is_sliding() {
            self.slide = None;
        }
    }

    pub fn answered(
        &mut self,
        ask: &HostAsk,
        outcome: &ConnectionOutcome,
    ) -> SwitchAnswer {
        let has_arrived = matches!(outcome, ConnectionOutcome::Connected { .. });
        if self.asked.as_ref() != Some(ask) {
            if has_arrived && self.is_under_way() {
                self.on.clone_from(&ask.host);
            }
            return SwitchAnswer::Overtaken;
        }
        match outcome {
            ConnectionOutcome::Connected { .. } => self.on.clone_from(&ask.host),
            ConnectionOutcome::Superseded => {}
            _ => self.go_back_from(&ask.host),
        }
        self.asked = None;
        SwitchAnswer::Awaited
    }

    fn go_back_from(
        &mut self,
        host: &str,
    ) {
        if self.on != host {
            self.slide_to(&self.on.clone());
        }
    }

    pub fn moved_to(
        &mut self,
        host: &str,
    ) {
        if self.is_under_way() || self.on == host {
            return;
        }
        if !self.on.is_empty() {
            self.slide_to(host);
        }
        self.on = host.to_owned();
    }

    fn slide_to(
        &mut self,
        host: &str,
    ) {
        let slide = match self.slide.take() {
            Some(under_way) if self.goes_back(&under_way, host) => CrossingSlide {
                stage: CrossingStage::Returning,
                ..under_way
            },
            _ => CrossingSlide::going(self.shown(), host),
        };
        self.slide = Some(slide);
    }

    fn goes_back(
        &self,
        slide: &CrossingSlide,
        host: &str,
    ) -> bool {
        slide.stage == CrossingStage::Going && slide.from == host && slide.to == self.shown()
    }

    fn is_sliding(&self) -> bool {
        self.slide
            .as_ref()
            .is_some_and(CrossingSlide::moves_by_itself)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    const HERE: &str = "local";
    const LAB: &str = "lab";
    const NAS: &str = "nas";

    fn slide(
        from: &str,
        to: &str,
        stage: CrossingStage,
    ) -> CrossingSlide {
        CrossingSlide {
            stage,
            ..CrossingSlide::going(from, to)
        }
    }

    fn state(
        on: &str,
        asked: Option<&str>,
        slide: Option<CrossingSlide>,
    ) -> HostCrossing {
        HostCrossing {
            on: on.into(),
            asked: asked.map(|host| ask(host, 1)),
            asks: 1,
            slide,
        }
    }

    fn ask(
        host: &str,
        number: u64,
    ) -> HostAsk {
        HostAsk {
            host: host.into(),
            number,
        }
    }

    fn arrived() -> ConnectionOutcome {
        ConnectionOutcome::Connected {
            status: ConnectionStatus::Ready,
        }
    }

    fn pressed(
        crossing: &mut HostCrossing,
        host: &str,
    ) -> HostAsk {
        crossing.chosen(host, ConnectionStatus::Ready).unwrap()
    }

    fn after(steps: impl FnOnce(&mut HostCrossing)) -> HostCrossing {
        let mut crossing = HostCrossing::on(HERE);
        steps(&mut crossing);
        crossing
    }

    #[test]
    fn a_press_shows_the_host_at_once_and_asks_for_it_once() {
        let mut crossing = HostCrossing::on(HERE);
        assert_eq!(crossing.chosen(HERE, ConnectionStatus::Ready), None);
        let lab = pressed(&mut crossing, LAB);
        assert_eq!(lab, ask(LAB, 1));
        assert_eq!(crossing.shown(), LAB);
        assert_eq!(crossing.chosen(LAB, ConnectionStatus::Ready), None);
        let going = slide(HERE, LAB, CrossingStage::Going);
        assert_eq!(crossing, state(HERE, Some(LAB), Some(going)));
        crossing.slid();
        assert_eq!(crossing, state(HERE, Some(LAB), None));
        assert_eq!(crossing.answered(&lab, &arrived()), SwitchAnswer::Awaited);
        assert_eq!(crossing, state(LAB, None, None));
    }

    #[test]
    fn going_back_while_the_switch_runs_works_at_once() {
        let mut crossing = HostCrossing::on(HERE);
        let [lab, here] = [LAB, HERE].map(|host| pressed(&mut crossing, host));
        let back = slide(HERE, LAB, CrossingStage::Returning);
        assert_eq!(crossing.slide(), Some(&back));
        crossing.slid();
        assert_eq!(crossing.answered(&lab, &arrived()), SwitchAnswer::Overtaken);
        assert_eq!((crossing.on.as_str(), crossing.shown()), (LAB, HERE));
        assert_eq!(crossing.answered(&here, &arrived()), SwitchAnswer::Awaited);
        assert_eq!((crossing.on.as_str(), crossing.asked), (HERE, None));
    }

    #[test]
    fn a_late_answer_to_an_older_press_undoes_nothing() {
        for late in [
            ConnectionOutcome::Superseded,
            ConnectionOutcome::HostRemoved,
            ConnectionOutcome::ConnectFailed(Error::OldCore),
        ] {
            for hosts in [[LAB, HERE, LAB], [LAB, NAS, LAB]] {
                let mut crossing = HostCrossing::on(HERE);
                let [first, _, last] = hosts.map(|host| pressed(&mut crossing, host));
                crossing.slid();
                let before = crossing.clone();
                assert_eq!(crossing.answered(&first, &late), SwitchAnswer::Overtaken);
                assert_eq!(crossing, before, "{late:?}");
                assert_eq!(crossing.answered(&last, &arrived()), SwitchAnswer::Awaited);
                assert_eq!((crossing.shown(), crossing.is_under_way()), (LAB, false));
                let settled = crossing.clone();
                crossing.answered(&first, &arrived());
                assert_eq!(crossing, settled);
            }
        }
    }

    #[test]
    fn a_retry_that_another_start_answered_ends_where_it_was() {
        let mut crossing = HostCrossing::on(HERE);
        let retry = crossing.chosen(HERE, ConnectionStatus::Disconnected);
        let answer = crossing.answered(&retry.unwrap(), &ConnectionOutcome::Superseded);
        assert_eq!(answer, SwitchAnswer::Awaited);
        assert_eq!(crossing, state(HERE, None, None));
    }

    #[test]
    fn a_refused_switch_slides_back_to_where_quiver_is() {
        let going = || slide(HERE, LAB, CrossingStage::Going);
        for refusal in [
            ConnectionOutcome::ConnectFailed(Error::OldCore),
            ConnectionOutcome::HostRemoved,
        ] {
            for (under_way, expected) in [
                (Some(going()), slide(HERE, LAB, CrossingStage::Returning)),
                (None, slide(LAB, HERE, CrossingStage::Going)),
            ] {
                let mut crossing = state(HERE, Some(LAB), under_way);
                let answer = crossing.answered(&ask(LAB, 1), &refusal);
                assert_eq!(answer, SwitchAnswer::Awaited);
                assert_eq!(crossing, state(HERE, None, Some(expected)));
            }
        }
    }

    #[test]
    fn a_refusal_after_an_older_switch_went_through_stays_on_that_host() {
        let mut crossing = HostCrossing::on(HERE);
        let [lab, nas] = [LAB, NAS].map(|host| pressed(&mut crossing, host));
        crossing.slid();
        assert_eq!(crossing.answered(&lab, &arrived()), SwitchAnswer::Overtaken);
        let refusal = ConnectionOutcome::ConnectFailed(Error::OldCore);
        assert_eq!(crossing.answered(&nas, &refusal), SwitchAnswer::Awaited);
        let back = slide(NAS, LAB, CrossingStage::Going);
        assert_eq!((crossing.shown(), crossing.slide()), (LAB, Some(&back)));
    }

    #[test]
    fn letting_go_of_a_neighbour_returns_or_goes_there() {
        let held = after(|crossing| crossing.held(LAB, 0.25));
        let expected = slide(HERE, LAB, CrossingStage::Held(0.25));
        assert_eq!((held.shown(), held.slide()), (HERE, Some(&expected)));
        let mut returning = held.clone();
        returning.let_go();
        let expected = slide(HERE, LAB, CrossingStage::Returning);
        assert_eq!(
            (returning.shown(), returning.slide()),
            (HERE, Some(&expected))
        );
        let mut going = held;
        assert_eq!(pressed(&mut going, LAB), ask(LAB, 1));
        let expected = slide(HERE, LAB, CrossingStage::Going);
        assert_eq!(going, state(HERE, Some(LAB), Some(expected)));
    }

    #[test]
    fn fingers_never_stop_a_slide_and_start_from_the_host_that_is_shown() {
        let mut crossing = after(|crossing| {
            assert!(crossing.chosen(LAB, ConnectionStatus::Ready).is_some());
            crossing.held(NAS, 0.5);
            crossing.let_go();
        });
        let going = slide(HERE, LAB, CrossingStage::Going);
        assert_eq!(crossing, state(HERE, Some(LAB), Some(going)));
        crossing.slid();
        crossing.held(NAS, 0.5);
        let held = slide(LAB, NAS, CrossingStage::Held(0.5));
        assert_eq!(crossing, state(HERE, Some(LAB), Some(held)));
    }

    #[test]
    fn a_switch_made_elsewhere_slides_too() {
        let crossing = after(|crossing| crossing.moved_to(LAB));
        let going = slide(HERE, LAB, CrossingStage::Going);
        assert_eq!((crossing.shown(), crossing.slide()), (LAB, Some(&going)));
        let same = after(|crossing| crossing.moved_to(HERE));
        assert_eq!(same, HostCrossing::on(HERE));
        let mut first = HostCrossing::default();
        first.moved_to(HERE);
        assert_eq!(first, HostCrossing::on(HERE));
    }

    #[test]
    fn what_the_stores_say_waits_for_the_answer_of_a_switch() {
        let mut crossing = state(HERE, Some(LAB), None);
        crossing.moved_to(LAB);
        assert_eq!(crossing, state(HERE, Some(LAB), None));
    }

    #[test]
    fn a_host_that_is_lost_is_tried_again_where_it_is() {
        let mut crossing = HostCrossing::on(LAB);
        assert_eq!(crossing.chosen(LAB, ConnectionStatus::Ready), None);
        let retry = crossing.chosen(LAB, ConnectionStatus::Disconnected);
        assert_eq!(retry, Some(ask(LAB, 1)));
        assert_eq!(crossing.slide(), None);
        assert_eq!(crossing.chosen(LAB, ConnectionStatus::Disconnected), None);
        let answer = crossing.answered(
            &ask(LAB, 1),
            &ConnectionOutcome::ConnectFailed(Error::OldCore),
        );
        assert_eq!(answer, SwitchAnswer::Awaited);
        assert_eq!(crossing, state(LAB, None, None));
    }
}
