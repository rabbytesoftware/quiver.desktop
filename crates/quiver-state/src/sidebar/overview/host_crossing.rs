use super::{CrossingSlide, CrossingStage, SwitchAnswer};
use crate::domain::ConnectionStatus;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostCrossing {
    on: String,
    asked: Option<String>,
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
        self.asked.as_deref().unwrap_or(&self.on)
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
    ) -> Option<String> {
        if self.shown() == host {
            return self.tried_again(status);
        }
        self.slide_to(host);
        self.asked = Some(host.to_owned());
        self.asked.clone()
    }

    fn tried_again(
        &mut self,
        status: ConnectionStatus,
    ) -> Option<String> {
        if self.is_under_way() || status != ConnectionStatus::Disconnected {
            return None;
        }
        self.asked = Some(self.on.clone());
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

    pub fn arrived(
        &mut self,
        host: &str,
    ) -> SwitchAnswer {
        self.on = host.to_owned();
        match self.asked.take_if(|asked| asked == host) {
            Some(_) => SwitchAnswer::Awaited,
            None => SwitchAnswer::Overtaken,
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

    pub fn failed(
        &mut self,
        host: &str,
    ) -> SwitchAnswer {
        if self.asked.as_deref() != Some(host) {
            return SwitchAnswer::Overtaken;
        }
        if self.on != host {
            let on = self.on.clone();
            self.slide_to(&on);
        }
        self.asked = None;
        SwitchAnswer::Awaited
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
            asked: asked.map(Into::into),
            slide,
        }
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
        assert_eq!(
            crossing.chosen(LAB, ConnectionStatus::Ready),
            Some(LAB.into())
        );
        assert_eq!(crossing.shown(), LAB);
        assert_eq!(crossing.chosen(LAB, ConnectionStatus::Ready), None);
        let going = slide(HERE, LAB, CrossingStage::Going);
        assert_eq!(crossing, state(HERE, Some(LAB), Some(going)));
        crossing.slid();
        assert_eq!(crossing, state(HERE, Some(LAB), None));
        assert_eq!(crossing.arrived(LAB), SwitchAnswer::Awaited);
        assert_eq!(crossing, HostCrossing::on(LAB));
    }

    #[test]
    fn going_back_while_the_switch_runs_works_at_once() {
        let mut crossing = HostCrossing::on(HERE);
        let asked = [LAB, HERE].map(|host| crossing.chosen(host, ConnectionStatus::Ready));
        assert_eq!(asked, [LAB, HERE].map(|host| Some(host.to_owned())));
        let back = slide(HERE, LAB, CrossingStage::Returning);
        assert_eq!(crossing, state(HERE, Some(HERE), Some(back)));
        crossing.slid();
        assert_eq!(crossing.arrived(LAB), SwitchAnswer::Overtaken);
        assert_eq!(crossing, state(LAB, Some(HERE), None));
        assert_eq!(crossing.arrived(HERE), SwitchAnswer::Awaited);
        assert_eq!(crossing, HostCrossing::on(HERE));
    }

    #[test]
    fn a_failure_of_an_older_switch_says_nothing() {
        let crossing = after(|crossing| {
            assert!(crossing.chosen(LAB, ConnectionStatus::Ready).is_some());
            assert!(crossing.chosen(NAS, ConnectionStatus::Ready).is_some());
            crossing.slid();
            assert_eq!(crossing.failed(LAB), SwitchAnswer::Overtaken);
        });
        assert_eq!(crossing, state(HERE, Some(NAS), None));
    }

    #[test]
    fn a_refused_switch_slides_back_to_where_quiver_is() {
        let going = || slide(HERE, LAB, CrossingStage::Going);
        for (under_way, expected) in [
            (Some(going()), slide(HERE, LAB, CrossingStage::Returning)),
            (None, slide(LAB, HERE, CrossingStage::Going)),
        ] {
            let mut crossing = state(HERE, Some(LAB), under_way);
            assert_eq!(crossing.failed(LAB), SwitchAnswer::Awaited);
            assert_eq!(crossing, state(HERE, None, Some(expected)));
        }
    }

    #[test]
    fn a_refusal_after_an_older_switch_went_through_stays_on_that_host() {
        let mut crossing = state(HERE, Some(NAS), None);
        assert_eq!(crossing.arrived(LAB), SwitchAnswer::Overtaken);
        assert_eq!(crossing.failed(NAS), SwitchAnswer::Awaited);
        let back = slide(NAS, LAB, CrossingStage::Going);
        assert_eq!(crossing, state(LAB, None, Some(back)));
    }

    #[test]
    fn letting_go_of_a_neighbour_returns_or_goes_there() {
        let held = after(|crossing| crossing.held(LAB, 0.25));
        let expected = slide(HERE, LAB, CrossingStage::Held(0.25));
        assert_eq!(held, state(HERE, None, Some(expected)));
        let mut returning = held.clone();
        returning.let_go();
        let expected = slide(HERE, LAB, CrossingStage::Returning);
        assert_eq!(returning, state(HERE, None, Some(expected)));
        let mut going = held;
        assert_eq!(going.chosen(LAB, ConnectionStatus::Ready), Some(LAB.into()));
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
        assert_eq!(crossing, state(LAB, None, Some(going)));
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
        assert_eq!(
            crossing.chosen(LAB, ConnectionStatus::Disconnected),
            Some(LAB.into())
        );
        assert_eq!(crossing.slide(), None);
        assert_eq!(crossing.chosen(LAB, ConnectionStatus::Disconnected), None);
        assert_eq!(crossing.failed(LAB), SwitchAnswer::Awaited);
        assert_eq!(crossing, HostCrossing::on(LAB));
    }
}
