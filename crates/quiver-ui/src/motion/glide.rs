use std::time::Duration;

use gpui::{App, Context, ElementId, Window};

use crate::motion::moment::Moment;
use crate::motion::pace::Pace;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Glide {
    from: f32,
    to: f32,
    course: Option<(Moment, Pace)>,
}

impl Glide {
    pub(crate) fn resting(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            course: None,
        }
    }

    fn begun(
        from: f32,
        to: f32,
        pace: Pace,
        now: Moment,
    ) -> Self {
        Self {
            from,
            to,
            course: Some((now, pace)),
        }
    }

    pub(crate) fn go_to(
        &mut self,
        target: f32,
        pace: Pace,
        now: Moment,
    ) {
        if (self.to - target).abs() < f32::EPSILON {
            return;
        }
        self.from = self.value(now);
        self.to = target;
        self.course = Some((now, pace));
    }

    pub(crate) fn travel_to(
        &mut self,
        target: f32,
        whole: Duration,
        now: Moment,
    ) {
        let left = (target - self.value(now)).abs();
        self.go_to(target, Pace::steady(whole.mul_f32(left)), now);
    }

    pub(crate) fn value(
        &self,
        now: Moment,
    ) -> f32 {
        let Some((started, pace)) = self.course else {
            return self.to;
        };
        let share = now.share_of(pace.span, &started);
        if share >= 1.0 {
            return self.to;
        }
        let progress = pace.curve.ease(share);
        self.from + (self.to - self.from) * progress
    }

    pub(crate) fn is_running(
        &self,
        now: Moment,
    ) -> bool {
        self.course
            .is_some_and(|(started, pace)| now.share_of(pace.span, &started) < 1.0)
    }
}

pub(crate) fn glided(
    id: impl Into<ElementId>,
    target: f32,
    pace: Pace,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = Moment::of(cx);
    let glide = window.use_keyed_state(id.into(), cx, |_, _| Glide::resting(target));
    let shown = glide.update(cx, |glide, _| {
        glide.go_to(target, pace, now);
        *glide
    });
    shown_now(shown, now, window)
}

pub(crate) fn followed(
    id: impl Into<ElementId>,
    held: Option<f32>,
    rest: f32,
    pace: Pace,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = Moment::of(cx);
    let begun = |_: &mut Window, _: &mut Context<Glide>| Glide::resting(held.unwrap_or_default());
    let glide = window.use_keyed_state(id.into(), cx, begun);
    let shown = glide.update(cx, |glide, _| {
        match held {
            Some(value) => *glide = Glide::resting(value),
            None => glide.go_to(rest, pace, now),
        }
        *glide
    });
    shown_now(shown, now, window)
}

pub(crate) fn entered(
    id: impl Into<ElementId>,
    pace: Pace,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = Moment::of(cx);
    let begin = |_: &mut Window, _: &mut Context<Glide>| Glide::begun(0.0, 1.0, pace, now);
    let glide = *window.use_keyed_state(id.into(), cx, begin).read(cx);
    shown_now(glide, now, window)
}

fn shown_now(
    glide: Glide,
    now: Moment,
    window: &Window,
) -> f32 {
    if glide.is_running(now) {
        window.request_animation_frame();
    }
    glide.value(now)
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use gpui::{div, Entity, IntoElement, Render, TestAppContext, VisualTestContext};

    use super::*;
    use crate::motion::cubic_bezier::CubicBezier;
    use crate::motion::easing::Easing;
    use crate::motion::wanted_motion::WantedMotion;

    const SPAN: Duration = Duration::from_millis(100);
    const PACE: Pace = Pace {
        span: SPAN,
        curve: Easing::Bezier(CubicBezier::new(0.0, 0.0, 1.0, 1.0)),
    };
    const HALF: Duration = Duration::from_millis(50);

    fn from_now() -> impl Fn(Duration) -> Moment {
        let start = Instant::now();
        move |after| Moment::when(start + after, WantedMotion::Full)
    }

    fn is_near(
        glide: &Glide,
        now: Moment,
        wanted: f32,
    ) -> bool {
        (glide.value(now) - wanted).abs() < 1e-3
    }

    #[test]
    fn a_glide_ends_exactly_on_its_target() {
        let at = from_now();
        let easing = Pace {
            curve: Easing::Bezier(CubicBezier::DEFAULT),
            ..PACE
        };
        let glide = Glide::begun(0.1, 0.3, easing, at(Duration::ZERO));
        for after in [SPAN, 2 * SPAN] {
            assert_eq!(glide.value(at(after)), 0.3, "{after:?}");
        }
    }

    #[test]
    fn a_glide_moves_to_its_target_and_rests_there() {
        let at = from_now();
        let mut glide = Glide::resting(0.0);
        assert!(is_near(&glide, at(Duration::ZERO), 0.0) && !glide.is_running(at(Duration::ZERO)));
        glide.go_to(10.0, PACE, at(Duration::ZERO));
        assert!(is_near(&glide, at(HALF), 5.0) && glide.is_running(at(HALF)));
        assert!(is_near(&glide, at(SPAN), 10.0) && !glide.is_running(at(SPAN)));
    }

    #[test]
    fn a_new_target_starts_from_the_value_shown() {
        let at = from_now();
        let mut glide = Glide::resting(0.0);
        glide.go_to(10.0, PACE, at(Duration::ZERO));
        glide.go_to(0.0, PACE, at(HALF));
        assert!(is_near(&glide, at(HALF), 5.0));
        assert!(is_near(&glide, at(SPAN), 2.5));
    }

    #[test]
    fn a_way_is_as_long_as_it_is_far_and_turns_where_it_is() {
        let at = from_now();
        let mut glide = Glide::resting(0.0);
        glide.travel_to(1.0, SPAN, at(Duration::ZERO));
        assert!(is_near(&glide, at(HALF), 0.5));
        glide.travel_to(0.0, SPAN, at(HALF));
        assert!(is_near(&glide, at(HALF), 0.5));
        assert!(is_near(&glide, at(HALF + HALF / 2), 0.25));
        assert!(is_near(&glide, at(SPAN), 0.0) && !glide.is_running(at(SPAN)));
    }

    #[test]
    fn the_same_target_keeps_its_course() {
        let at = from_now();
        let mut glide = Glide::resting(0.0);
        glide.go_to(10.0, PACE, at(Duration::ZERO));
        glide.go_to(10.0, PACE, at(HALF));
        assert!(is_near(&glide, at(HALF), 5.0));
    }

    #[test]
    fn a_glide_asks_for_no_frame_when_less_motion_is_wanted() {
        let now = Moment::when(Instant::now(), WantedMotion::Reduced);
        let mut glide = Glide::resting(0.0);
        glide.go_to(10.0, PACE, now);
        assert_eq!((glide.value(now), glide.is_running(now)), (10.0, false));
    }

    struct Moving {
        held: Option<f32>,
        target: f32,
        shown: [f32; 3],
    }

    impl Render for Moving {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            self.shown = [
                glided("glided", self.target, PACE, window, cx),
                followed("followed", self.held, 1.0, PACE, window, cx),
                entered("entered", PACE, window, cx),
            ];
            div()
        }
    }

    fn open(
        wanted: WantedMotion,
        cx: &mut TestAppContext,
    ) -> (Entity<Moving>, &mut VisualTestContext) {
        cx.update(|cx| wanted.install(cx));
        cx.add_window_view(|_, _| Moving {
            held: Some(0.4),
            target: 0.0,
            shown: [0.0; 3],
        })
    }

    fn shown_after(
        span: Duration,
        view: &Entity<Moving>,
        cx: &mut VisualTestContext,
    ) -> [f32; 3] {
        cx.executor().advance_clock(span);
        view.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        view.read_with(cx, |view, _| view.shown)
    }

    fn let_go(
        view: &Entity<Moving>,
        cx: &mut VisualTestContext,
    ) {
        view.update(cx, |view, _| {
            view.held = None;
            view.target = 1.0;
        });
    }

    #[gpui::test]
    fn everything_moves_to_its_place_from_where_it_was_let_go(cx: &mut TestAppContext) {
        let (view, cx) = open(WantedMotion::Full, cx);
        assert_eq!(shown_after(SPAN, &view, cx), [0.0, 0.4, 1.0]);
        let_go(&view, cx);
        assert_eq!(shown_after(Duration::ZERO, &view, cx), [0.0, 0.4, 1.0]);
        let [glided, followed, _] = shown_after(HALF, &view, cx);
        assert!((glided - 0.5).abs() < 1e-3 && (followed - 0.7).abs() < 1e-3);
        assert_eq!(shown_after(HALF, &view, cx), [1.0; 3]);
    }

    #[gpui::test]
    fn everything_is_in_its_place_at_once_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        let (view, cx) = open(WantedMotion::Reduced, cx);
        let shown = |cx: &VisualTestContext| view.read_with(cx, |view, _| view.shown);
        assert_eq!(shown(cx), [0.0, 0.4, 1.0], "the fingers still lead");
        let_go(&view, cx);
        assert_eq!(shown_after(Duration::ZERO, &view, cx), [1.0; 3]);
    }

    #[gpui::test]
    fn what_is_on_its_way_arrives_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        let (view, cx) = open(WantedMotion::Full, cx);
        let_go(&view, cx);
        assert!(shown_after(HALF, &view, cx) != [1.0; 3]);
        cx.update(|_, cx| WantedMotion::Reduced.install(cx));
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |view, _| view.shown), [1.0; 3]);
    }
}
