use std::time::Instant;

use gpui::{App, Context, ElementId, Window};

use crate::motion::pace::Pace;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Glide {
    from: f32,
    to: f32,
    course: Option<(Instant, Pace)>,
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
        now: Instant,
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
        now: Instant,
    ) {
        if (self.to - target).abs() < f32::EPSILON {
            return;
        }
        self.from = self.value(now);
        self.to = target;
        self.course = Some((now, pace));
    }

    pub(crate) fn value(
        &self,
        now: Instant,
    ) -> f32 {
        let Some((started, pace)) = self.course else {
            return self.to;
        };
        let elapsed = elapsed_fraction(started, pace, now);
        if elapsed >= 1.0 {
            return self.to;
        }
        let progress = pace.curve.ease(elapsed);
        self.from + (self.to - self.from) * progress
    }

    pub(crate) fn is_running(
        &self,
        now: Instant,
    ) -> bool {
        self.course
            .is_some_and(|(started, pace)| elapsed_fraction(started, pace, now) < 1.0)
    }
}

fn elapsed_fraction(
    started: Instant,
    pace: Pace,
    now: Instant,
) -> f32 {
    let elapsed = now.saturating_duration_since(started).as_secs_f32();
    (elapsed / pace.span.as_secs_f32()).clamp(0.0, 1.0)
}

pub(crate) fn glided(
    id: impl Into<ElementId>,
    target: f32,
    pace: Pace,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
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
    let now = cx.background_executor().now();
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
    let now = cx.background_executor().now();
    let begin = |_: &mut Window, _: &mut Context<Glide>| Glide::begun(0.0, 1.0, pace, now);
    let glide = *window.use_keyed_state(id.into(), cx, begin).read(cx);
    shown_now(glide, now, window)
}

fn shown_now(
    glide: Glide,
    now: Instant,
    window: &Window,
) -> f32 {
    if glide.is_running(now) {
        window.request_animation_frame();
    }
    glide.value(now)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{div, IntoElement, Render, TestAppContext};

    use super::*;
    use crate::motion::cubic_bezier::CubicBezier;
    use crate::motion::easing::Easing;

    const SPAN: Duration = Duration::from_millis(100);
    const PACE: Pace = Pace {
        span: SPAN,
        curve: Easing::Bezier(CubicBezier::new(0.0, 0.0, 1.0, 1.0)),
    };
    const HALF: Duration = Duration::from_millis(50);

    fn is_near(
        glide: &Glide,
        now: Instant,
        wanted: f32,
    ) -> bool {
        (glide.value(now) - wanted).abs() < 1e-3
    }

    #[test]
    fn a_glide_ends_exactly_on_its_target() {
        let start = Instant::now();
        let easing = Pace {
            curve: Easing::Bezier(CubicBezier::DEFAULT),
            ..PACE
        };
        let glide = Glide::begun(0.1, 0.3, easing, start);
        for after in [SPAN, 2 * SPAN] {
            assert_eq!(glide.value(start + after), 0.3, "{after:?}");
        }
    }

    #[test]
    fn a_glide_moves_to_its_target_and_rests_there() {
        let start = Instant::now();
        let mut glide = Glide::resting(0.0);
        assert!(is_near(&glide, start, 0.0) && !glide.is_running(start));
        glide.go_to(10.0, PACE, start);
        assert!(is_near(&glide, start + HALF, 5.0) && glide.is_running(start + HALF));
        assert!(is_near(&glide, start + SPAN, 10.0) && !glide.is_running(start + SPAN));
    }

    #[test]
    fn a_new_target_starts_from_the_value_shown() {
        let start = Instant::now();
        let mut glide = Glide::resting(0.0);
        glide.go_to(10.0, PACE, start);
        glide.go_to(0.0, PACE, start + HALF);
        assert!(is_near(&glide, start + HALF, 5.0));
        assert!(is_near(&glide, start + SPAN, 2.5));
    }

    #[test]
    fn the_same_target_keeps_its_course() {
        let start = Instant::now();
        let mut glide = Glide::resting(0.0);
        glide.go_to(10.0, PACE, start);
        glide.go_to(10.0, PACE, start + HALF);
        assert!(is_near(&glide, start + HALF, 5.0));
    }

    struct Following {
        held: Option<f32>,
        shown: f32,
    }

    impl Render for Following {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            self.shown = followed("following", self.held, 1.0, PACE, window, cx);
            div()
        }
    }

    #[gpui::test]
    fn what_is_followed_glides_to_its_rest_from_where_it_was_let_go(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, _| Following {
            held: Some(0.4),
            shown: 0.0,
        });
        let mut shown_after = |span: Duration, held: Option<f32>| {
            cx.executor().advance_clock(span);
            view.update(cx, |view, cx| {
                view.held = held;
                cx.notify();
            });
            cx.run_until_parked();
            view.read_with(cx, |view, _| view.shown)
        };
        assert_eq!(shown_after(SPAN, Some(0.4)), 0.4);
        assert_eq!(shown_after(Duration::ZERO, None), 0.4);
        assert!((shown_after(HALF, None) - 0.7).abs() < 1e-3);
        assert_eq!(shown_after(HALF, None), 1.0);
    }
}
