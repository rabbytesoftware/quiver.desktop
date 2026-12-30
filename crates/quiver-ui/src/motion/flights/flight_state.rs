use gpui::{Bounds, Pixels, Size};

use crate::motion::flights::aloft::Aloft;
use crate::motion::flights::place::Place;
use crate::motion::flights::standing::Standing;
use crate::motion::flights::trip::Trip;
use crate::motion::flights::under_way::UnderWay;
use crate::motion::moment::Moment;

#[derive(Default)]
pub(super) struct FlightState {
    standing: Vec<Standing>,
    under_way: Option<UnderWay>,
}

impl FlightState {
    fn named(
        &self,
        name: &str,
    ) -> Option<&Standing> {
        self.standing.iter().find(|standing| standing.name == name)
    }

    pub fn place_of(
        &self,
        name: &str,
    ) -> Option<Bounds<Pixels>> {
        self.named(name).map(|standing| standing.landing.bounds)
    }

    pub fn is_under_way(&self) -> bool {
        self.under_way.is_some()
    }

    pub fn take_off(
        &mut self,
        trip: Trip,
    ) {
        let from = self.named(&trip.from);
        let from = from.filter(|from| from.landing.is_in_view());
        self.under_way = from.map(|from| UnderWay::new(from, trip));
    }

    pub fn end(&mut self) {
        self.under_way = None;
    }

    pub fn begin_frame(
        &mut self,
        now: Moment,
        window: Size<Pixels>,
    ) {
        self.standing.clear();
        self.under_way = self
            .under_way
            .take()
            .and_then(|under_way| under_way.at(now, window));
    }

    pub fn stand(
        &mut self,
        standing: Standing,
    ) {
        self.standing.push(standing);
    }

    pub fn settle(&mut self) {
        if let Some(under_way) = &mut self.under_way {
            under_way.settle(&self.standing);
        }
    }

    pub fn may_land_at(
        &self,
        place: &Place,
    ) -> bool {
        self.under_way
            .as_ref()
            .is_some_and(|under_way| under_way.may_land_at(place))
    }

    pub fn is_awaited_at(
        &self,
        name: &str,
        bounds: Bounds<Pixels>,
    ) -> bool {
        self.under_way
            .as_ref()
            .is_some_and(|under_way| under_way.is_awaited_at(name, bounds))
    }

    fn is_awaited(
        &self,
        standing: &Standing,
    ) -> bool {
        self.is_awaited_at(&standing.name, standing.landing.bounds)
    }

    pub fn lands_on(&self) -> Option<&Standing> {
        self.standing
            .iter()
            .find(|standing| self.is_awaited(standing))
    }

    pub fn passed_over(&self) -> Vec<Standing> {
        let is_passed_over =
            |standing: &&Standing| self.may_land_at(&standing.place) && !self.is_awaited(standing);
        self.standing
            .iter()
            .filter(is_passed_over)
            .cloned()
            .collect()
    }

    pub fn aloft(&self) -> Option<Aloft> {
        self.under_way.as_ref()?.aloft()
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use gpui::{div, point, px, size, IntoElement};

    use super::*;
    use crate::motion::flights::art_look::ArtLook;
    use crate::motion::flights::flight_way::FlightWay;
    use crate::motion::flights::landing::Landing;
    use crate::motion::flights::overlay::Overlay;
    use crate::motion::wanted_motion::WantedMotion;

    const CARD: Bounds<Pixels> = bounds(20.0, 400.0, 200.0);
    const BANNER: Bounds<Pixels> = bounds(420.0, 100.0, 600.0);
    const PAGE: Bounds<Pixels> = bounds(0.0, 0.0, 1200.0);
    const WINDOW: Size<Pixels> = size_of(1200.0, 800.0);
    const OUTWARD: Duration = Duration::from_millis(460);
    const BACK: Duration = Duration::from_millis(400);

    const fn size_of(
        width: f32,
        height: f32,
    ) -> Size<Pixels> {
        Size {
            width: px(width),
            height: px(height),
        }
    }

    const fn bounds(
        left: f32,
        top: f32,
        width: f32,
    ) -> Bounds<Pixels> {
        Bounds {
            origin: gpui::Point {
                x: px(left),
                y: px(top),
            },
            size: size_of(width, width / 2.0),
        }
    }

    fn place(exact: &'static str) -> Place {
        Place::new(exact, "arrow")
    }

    fn standing(
        name: &'static str,
        exact: &'static str,
        bounds: Bounds<Pixels>,
    ) -> Standing {
        Standing {
            name: name.into(),
            place: place(exact),
            landing: Landing {
                bounds,
                view: PAGE,
                look: ArtLook::Card,
            },
            draw: Rc::new(|_, _, _| div().into_any_element()),
            overlay: Overlay::default(),
        }
    }

    fn taken_off(way: FlightWay) -> FlightState {
        let mut flight = FlightState::default();
        flight.stand(standing("start", "x", CARD));
        flight.take_off(Trip::new("start", place("x"), way));
        flight
    }

    fn frame(
        flight: &mut FlightState,
        now: Instant,
        found: Option<Bounds<Pixels>>,
    ) -> Option<Bounds<Pixels>> {
        flight.begin_frame(Moment::when(now, WantedMotion::Full), WINDOW);
        if let Some(found) = found {
            flight.stand(standing("banner", "x", found));
        }
        flight.settle();
        flight.aloft().map(|aloft| aloft.bounds)
    }

    #[test]
    fn it_leaves_the_card_grows_whole_and_ends_on_the_banner() {
        for (way, span) in [(FlightWay::Outward, OUTWARD), (FlightWay::Back, BACK)] {
            let (mut flight, start) = (taken_off(way), Instant::now());
            for _ in 0..2 {
                assert_eq!(frame(&mut flight, start, Some(BANNER)), Some(CARD));
            }
            for part in 1..4 {
                let now = start + span * part / 4;
                let shown = frame(&mut flight, now, Some(BANNER)).unwrap();
                assert!(CARD.left() < shown.left() && shown.right() < BANNER.right());
                let height = f32::from(shown.size.height);
                assert!((f32::from(shown.size.width) - 2.0 * height).abs() < 1e-3);
            }
            let last = start + span - Duration::from_millis(1);
            assert!(frame(&mut flight, last, Some(BANNER)).is_some(), "{way:?}");
            assert_eq!(frame(&mut flight, start + span, Some(BANNER)), None);
            assert!(!flight.is_under_way(), "{way:?}");
        }
    }

    #[test]
    fn its_time_begins_once_a_frame_has_shown_it() {
        let mut flight = taken_off(FlightWay::Outward);
        assert!(
            !flight.is_awaited_at("banner", BANNER),
            "nothing is drawn yet"
        );
        let start = Instant::now();
        let slow = Duration::from_secs(5);
        for now in [start, start + slow] {
            assert_eq!(frame(&mut flight, now, Some(BANNER)), Some(CARD));
        }
        let halfway = frame(&mut flight, start + slow + OUTWARD / 2, Some(BANNER));
        assert!(halfway.is_some_and(|shown| shown.left() > CARD.left()));
        assert!(flight.is_awaited_at("banner", BANNER));
        assert!(!flight.is_awaited_at("another", BANNER));
    }

    #[test]
    fn it_follows_a_banner_that_moves_on_its_page() {
        let (mut flight, start) = (taken_off(FlightWay::Outward), Instant::now());
        frame(&mut flight, start, Some(BANNER));
        frame(&mut flight, start, Some(BANNER));
        let moved = Bounds::new(BANNER.origin + point(px(0.0), px(40.0)), BANNER.size);
        let now = start + OUTWARD / 2;
        let shown = frame(&mut flight, now, Some(BANNER)).unwrap();
        let lower = frame(&mut flight, now, Some(moved)).unwrap();
        assert!(shown.top() < lower.top() && shown.left() == lower.left());
    }

    #[test]
    fn a_place_that_is_missing_or_out_of_view_is_no_landing() {
        let below = bounds(420.0, 700.0, 600.0);
        for found in [None, Some(below)] {
            let mut flight = taken_off(FlightWay::Back);
            assert_eq!(frame(&mut flight, Instant::now(), found), None, "{found:?}");
        }
    }

    #[test]
    fn only_the_way_back_needs_a_place_that_is_wholly_in_view() {
        let cut = bounds(420.0, 400.0, 600.0);
        for (way, flies) in [(FlightWay::Outward, true), (FlightWay::Back, false)] {
            let mut flight = taken_off(way);
            let shown = frame(&mut flight, Instant::now(), Some(cut));
            assert_eq!(shown.is_some(), flies, "{way:?}");
        }
    }

    #[test]
    fn it_lands_on_the_exact_place_or_else_on_the_first_and_stays_there() {
        const CUT: Bounds<Pixels> = bounds(20.0, 550.0, 200.0);
        const FIRST: Bounds<Pixels> = bounds(20.0, 100.0, 200.0);
        const SECOND: Bounds<Pixels> = bounds(20.0, 300.0, 200.0);
        for (exact, awaited) in [
            ("x", [false, false, true, false]),
            ("y", [false, true, false, false]),
        ] {
            let mut flight = taken_off(FlightWay::Back);
            let cards = [
                standing("cut", "x", CUT),
                standing("first", "z", FIRST),
                standing("second", exact, SECOND),
                standing("second", exact, BANNER),
            ];
            for _ in 0..2 {
                flight.begin_frame(Moment::when(Instant::now(), WantedMotion::Full), WINDOW);
                cards.iter().cloned().for_each(|card| flight.stand(card));
                flight.settle();
                assert_eq!(
                    cards.each_ref().map(|card| flight.is_awaited(card)),
                    awaited
                );
                assert_eq!(flight.passed_over().len(), 3);
            }
        }
    }

    #[test]
    fn a_place_nobody_stands_at_lets_nothing_take_off() {
        let mut flight = FlightState::default();
        flight.take_off(Trip::new("nowhere", place("x"), FlightWay::Back));
        assert!(!flight.is_under_way());
    }

    #[test]
    fn a_picture_out_of_view_starts_no_flight() {
        let above = bounds(20.0, -300.0, 200.0);
        let mut flight = FlightState::default();
        flight.stand(standing("start", "x", above));
        flight.take_off(Trip::new("start", place("x"), FlightWay::Outward));
        assert!(!flight.is_under_way());
    }

    #[test]
    fn a_resize_ends_it() {
        let (mut flight, start) = (taken_off(FlightWay::Outward), Instant::now());
        frame(&mut flight, start, Some(BANNER));
        frame(&mut flight, start, Some(BANNER));
        let narrower = size(px(800.0), px(800.0));
        let now = Moment::when(start + OUTWARD / 2, WantedMotion::Full);
        flight.begin_frame(now, narrower);
        assert!(!flight.is_under_way());
    }

    #[test]
    fn nothing_flies_nor_flies_on_when_less_motion_is_wanted() {
        for frames_before in 0..3 {
            let mut flight = taken_off(FlightWay::Outward);
            let now = Instant::now();
            for _ in 0..frames_before {
                frame(&mut flight, now, Some(BANNER));
            }
            assert!(flight.is_under_way());
            flight.begin_frame(Moment::when(now, WantedMotion::Reduced), WINDOW);
            assert!(!flight.is_under_way(), "{frames_before}");
        }
    }

    #[test]
    fn only_the_places_of_the_last_frame_are_known() {
        let mut flight = FlightState::default();
        frame(&mut flight, Instant::now(), Some(BANNER));
        assert_eq!(flight.place_of("banner"), Some(BANNER));
        frame(&mut flight, Instant::now(), None);
        assert_eq!(flight.place_of("banner"), None);
    }
}
