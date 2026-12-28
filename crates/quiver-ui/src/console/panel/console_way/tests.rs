use std::time::Instant;

use gpui::{px, size, Bounds, Point};

use super::*;
use crate::motion::wanted_motion::WantedMotion;

const HALF: Duration = Duration::from_micros(166_500);
const QUARTER: Duration = Duration::from_micros(83_250);

fn card(page: f32) -> ConsoleCard {
    ConsoleCard::standing_at(Bounds::new(Point::default(), size(px(900.0), px(page))))
}

fn from_now(wanted: WantedMotion) -> impl Fn(Duration) -> Moment {
    let start = Instant::now();
    move |after| Moment::when(start + after, wanted)
}

fn seen(
    way: &ConsoleWay,
    now: Moment,
) -> Option<(f32, bool)> {
    let stage = way.stage_at(now)?;
    let thousandths = (stage.shown * 1000.0).round() / 1000.0;
    Some((thousandths, stage.is_leaving))
}

#[test]
fn half_the_way_takes_half_the_time_in_both_directions() {
    let at = from_now(WantedMotion::Full);
    let (mut way, card) = (ConsoleWay::default(), card(800.0));
    assert_eq!(way.stage_at(at(Duration::ZERO)), None);
    way.set_out(true, &card, at(Duration::ZERO));
    for (after, shown) in [
        (Duration::ZERO, 0.0),
        (HALF, 0.5),
        (ConsoleWay::WHOLE_HEIGHT, 1.0),
    ] {
        assert_eq!(seen(&way, at(after)), Some((shown, false)), "{after:?}");
    }
    way.set_out(false, &card, at(ConsoleWay::WHOLE_HEIGHT));
    for (after, seen_then) in [
        (Duration::ZERO, Some((1.0, true))),
        (HALF, Some((0.5, true))),
        (ConsoleWay::WHOLE_HEIGHT, None),
    ] {
        assert_eq!(
            seen(&way, at(ConsoleWay::WHOLE_HEIGHT + after)),
            seen_then,
            "{after:?}"
        );
    }
}

#[test]
fn it_turns_round_where_it_is_as_often_as_it_is_asked() {
    let at = from_now(WantedMotion::Full);
    let (mut way, card) = (ConsoleWay::default(), card(800.0));
    let mut now = Duration::ZERO;
    for (is_open, lasts, begins, ends) in [
        (true, HALF, 0.0, 0.5),
        (false, QUARTER, 0.5, 0.25),
        (true, HALF, 0.25, 0.75),
        (false, QUARTER, 0.75, 0.5),
    ] {
        way.set_out(is_open, &card, at(now));
        assert_eq!(seen(&way, at(now)), Some((begins, !is_open)));
        now += lasts;
        assert_eq!(seen(&way, at(now)), Some((ends, !is_open)));
    }
    assert_eq!(seen(&way, at(now + HALF)), None);
}

#[test]
fn a_lower_console_moves_as_fast_and_is_there_sooner() {
    let at = from_now(WantedMotion::Full);
    let mut way = ConsoleWay::default();
    way.set_out(true, &card(170.0), at(Duration::ZERO));
    assert_eq!(seen(&way, at(QUARTER)), Some((0.5, false)));
    assert_eq!(seen(&way, at(HALF)), Some((1.0, false)));
    assert!(!way.shown.is_running(at(HALF)));
}

#[test]
fn it_asks_for_no_frame_once_it_has_arrived() {
    let at = from_now(WantedMotion::Full);
    let (mut way, card) = (ConsoleWay::default(), card(800.0));
    let mut now = Duration::ZERO;
    for is_open in [true, false] {
        way.set_out(is_open, &card, at(now));
        assert!(way.shown.is_running(at(now + HALF)));
        now += ConsoleWay::WHOLE_HEIGHT;
        assert!(!way.shown.is_running(at(now)));
    }
}

#[test]
fn it_is_there_and_gone_at_once_when_less_motion_is_wanted() {
    let now = from_now(WantedMotion::Reduced)(Duration::ZERO);
    let (mut way, card) = (ConsoleWay::default(), card(800.0));
    for (is_open, stage) in [(true, Some(ConsoleStage::OPEN)), (false, None)] {
        way.set_out(is_open, &card, now);
        assert_eq!(
            (way.stage_at(now), way.shown.is_running(now)),
            (stage, false)
        );
    }
}
