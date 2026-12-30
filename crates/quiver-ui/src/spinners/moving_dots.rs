use std::time::Duration;

use gpui::{App, ElementId, Window};

use crate::motion::repeated::Repeated;
use crate::spinners::dot_grid::Dots;
use crate::spinners::stepped_time::stepped_time;

pub(crate) fn moving_dots(
    what: Repeated,
    after: impl Fn(Duration) -> Dots,
    id: ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Dots {
    if !what.goes_on(cx) {
        return after(Duration::ZERO);
    }
    after(stepped_time(what, id, window, cx))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::prelude::*;
    use gpui::{div, Context, TestAppContext};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;
    use crate::spinners::downloading_dots::downloading_dots;
    use crate::spinners::glyph_dots::running_dots;
    use crate::spinners::spinner_clock::STEP;

    type After = fn(Duration) -> Dots;

    const MARKS: [(Repeated, After); 2] = [
        (Repeated::RunningDots, running_dots),
        (Repeated::DownloadingDots, downloading_dots),
    ];

    struct Mark {
        what: Repeated,
        after: After,
        drawn: Rc<RefCell<Vec<Dots>>>,
    }

    impl Render for Mark {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let dots = moving_dots(self.what, self.after, "mark".into(), window, cx);
            self.drawn.borrow_mut().push(dots);
            div()
        }
    }

    fn drawn_until(
        time: Duration,
        (what, after): (Repeated, After),
        cx: &mut TestAppContext,
    ) -> Vec<Dots> {
        let drawn = Rc::new(RefCell::new(Vec::new()));
        let (mark, cx) = cx.add_window_view(|_, _| Mark {
            what,
            after,
            drawn: Rc::clone(&drawn),
        });
        drawn.take();
        cx.executor().advance_clock(time);
        mark.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.update(|window, _| window.remove_window());
        drawn.take()
    }

    #[gpui::test]
    fn a_mark_shows_the_dots_of_its_last_step(cx: &mut TestAppContext) {
        const STEPS: u32 = 20;
        for (what, after) in MARKS {
            let steps = (1..=STEPS).chain([STEPS]);
            let expected: Vec<Dots> = steps.map(|step| after(STEP * step)).collect();
            let drawn = drawn_until(STEP * STEPS + STEP / 2, (what, after), cx);
            assert_eq!(drawn, expected, "{what:?}");
            cx.executor().advance_clock(STEP / 2);
        }
    }

    #[gpui::test]
    fn a_mark_stands_on_its_first_dots_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        cx.update(|cx| WantedMotion::Reduced.install(cx));
        for (what, after) in MARKS {
            let drawn = drawn_until(STEP * 3, (what, after), cx);
            assert_eq!(drawn, [after(Duration::ZERO)], "{what:?}");
        }
    }
}
