use std::time::Duration;

use gpui::{Animation, AnimationExt, AnyElement, App, ElementId, IntoElement};

use crate::motion::repeated::Repeated;

pub(crate) fn repeating<E: IntoElement + 'static>(
    what: Repeated,
    still: E,
    id: ElementId,
    period: Duration,
    draw: impl Fn(E, f32) -> E + 'static,
    cx: &App,
) -> AnyElement {
    if !what.goes_on(cx) {
        return still.into_any_element();
    }
    still
        .with_animation(id, Animation::new(period).repeat(), draw)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{div, Context, Render, TestAppContext, Window};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;

    const PERIOD: Duration = Duration::from_secs(1);

    struct Host {
        steps: Rc<Cell<usize>>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let steps = Rc::clone(&self.steps);
            let draw = move |still, _| {
                steps.set(steps.get() + 1);
                still
            };
            repeating(
                Repeated::RunningDots,
                div(),
                "loop".into(),
                PERIOD,
                draw,
                cx,
            )
        }
    }

    #[gpui::test]
    fn what_repeats_stands_still_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        for (wanted, moves) in [(WantedMotion::Full, true), (WantedMotion::Reduced, false)] {
            cx.update(|cx| wanted.install(cx));
            let steps = Rc::new(Cell::new(0));
            let drawn = Rc::clone(&steps);
            cx.add_window_view(|_, _| Host { steps });
            assert_eq!(drawn.get() > 0, moves, "{wanted:?}");
        }
    }
}
