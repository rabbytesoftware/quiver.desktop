use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, App, Div, ElementId, Hsla, Window};

use crate::motion::repeated::Repeated;
use crate::spinners::dot_grid::{dot_grid, dots_from_bits, Dots};
use crate::spinners::flicker_spinner::FlickerSpinner;
use crate::spinners::glyph_dots::{running_dots, ARROW_UP, BANG};
use crate::spinners::glyph_kind::GlyphKind;
use crate::spinners::stepped_time::stepped_time;

const SIZE: f32 = 16.0;

#[derive(IntoElement)]
pub struct StatusGlyph {
    id: ElementId,
    kind: GlyphKind,
    size: f32,
    color: Option<Hsla>,
}

impl StatusGlyph {
    pub fn new(
        id: impl Into<ElementId>,
        kind: GlyphKind,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            size: SIZE,
            color: None,
        }
    }

    pub fn size(
        mut self,
        size: f32,
    ) -> Self {
        self.size = size;
        self
    }

    pub fn color(
        mut self,
        color: Hsla,
    ) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for StatusGlyph {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (size, color) = (self.size, self.color);
        match self.kind {
            GlyphKind::Busy => FlickerSpinner::new(self.id)
                .size(size)
                .when_some(color, |spinner, color| spinner.color(color))
                .into_any_element(),
            GlyphKind::NeedsAttention => {
                still(dots_from_bits(&BANG), size, color).into_any_element()
            }
            GlyphKind::UpdateAvailable => {
                still(dots_from_bits(&ARROW_UP), size, color).into_any_element()
            }
            GlyphKind::Running => {
                still(dots_of_a_run(self.id, window, cx), size, color).into_any_element()
            }
        }
    }
}

fn dots_of_a_run(
    id: ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Dots {
    if !Repeated::RunningDots.goes_on(cx) {
        return running_dots(Duration::ZERO);
    }
    running_dots(stepped_time(Repeated::RunningDots, id, window, cx))
}

fn still(
    dots: Dots,
    size: f32,
    color: Option<Hsla>,
) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .child(dot_grid(dots, size, color))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use gpui::{Context, Entity, TestAppContext, VisualTestContext};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;
    use crate::spinners::spinner_clock::STEP;

    const JUST_BEFORE: Duration = Duration::from_millis(1);
    const TEN_SECONDS: Duration = Duration::from_secs(10);
    const STEPS_IN_TEN_SECONDS: usize = 111;

    struct Host {
        draws: Rc<Cell<usize>>,
        marks: Vec<GlyphKind>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            self.draws.set(self.draws.get() + 1);
            let marks = self.marks.iter().enumerate();
            div().children(marks.map(|(index, kind)| StatusGlyph::new(index, *kind)))
        }
    }

    struct Run {
        drawn: Rc<RefCell<Vec<Dots>>>,
    }

    impl Render for Run {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let dots = dots_of_a_run("run".into(), window, cx);
            self.drawn.borrow_mut().push(dots);
            div()
        }
    }

    fn draws_of<'a>(
        marks: &[GlyphKind],
        cx: &'a mut TestAppContext,
    ) -> (Rc<Cell<usize>>, Entity<Host>, &'a mut VisualTestContext) {
        let draws = Rc::new(Cell::new(0));
        let (host, cx) = cx.add_window_view(|_, _| Host {
            draws: Rc::clone(&draws),
            marks: marks.to_vec(),
        });
        draws.set(0);
        (draws, host, cx)
    }

    #[gpui::test]
    fn marks_and_spinners_are_drawn_together_once_a_step_and_not_in_between(
        cx: &mut TestAppContext
    ) {
        use GlyphKind::{Busy, Running};
        for marks in [&[Running][..], &[Running; 3], &[Running, Busy, Running]] {
            let (draws, _, cx) = draws_of(marks, cx);
            cx.executor().advance_clock(STEP - JUST_BEFORE);
            assert_eq!(draws.get(), 0, "{marks:?}");
            cx.executor().advance_clock(JUST_BEFORE);
            assert_eq!(draws.get(), 1, "{marks:?}");
            cx.update(|window, _| window.remove_window());
        }
    }

    #[gpui::test]
    fn a_mark_that_comes_between_two_steps_is_drawn_with_the_others(cx: &mut TestAppContext) {
        let (draws, host, cx) = draws_of(&[GlyphKind::Running], cx);
        cx.executor().advance_clock(STEP / 2);
        host.update(cx, |host, cx| {
            host.marks.push(GlyphKind::Running);
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(draws.get(), 1);
        cx.executor().advance_clock(STEP);
        assert_eq!(draws.get(), 2);
    }

    #[gpui::test]
    fn ten_seconds_draw_once_a_step_or_never_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        for (wanted, expected) in [
            (WantedMotion::Full, STEPS_IN_TEN_SECONDS),
            (WantedMotion::Reduced, 0),
        ] {
            cx.update(|cx| wanted.install(cx));
            let (draws, _, cx) = draws_of(&[GlyphKind::Running; 2], cx);
            cx.executor().advance_clock(TEN_SECONDS);
            assert_eq!(draws.get(), expected, "{wanted:?}");
            cx.update(|window, _| window.remove_window());
        }
    }

    #[gpui::test]
    fn a_run_shows_the_dots_of_its_last_step(cx: &mut TestAppContext) {
        const STEPS: u32 = 20;
        let drawn = Rc::new(RefCell::new(Vec::new()));
        let (run, cx) = cx.add_window_view(|_, _| Run {
            drawn: Rc::clone(&drawn),
        });
        drawn.take();
        cx.executor().advance_clock(STEP * STEPS + STEP / 2);
        run.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let steps = (1..=STEPS).chain([STEPS]);
        let expected: Vec<Dots> = steps.map(|step| running_dots(STEP * step)).collect();
        assert_eq!(drawn.take(), expected);
    }

    #[gpui::test]
    fn a_run_stands_on_its_first_dots_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        cx.update(|cx| WantedMotion::Reduced.install(cx));
        let drawn = Rc::new(RefCell::new(Vec::new()));
        let (run, cx) = cx.add_window_view(|_, _| Run {
            drawn: Rc::clone(&drawn),
        });
        drawn.take();
        cx.executor().advance_clock(STEP * 3);
        run.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(drawn.take(), [running_dots(Duration::ZERO)]);
    }
}
