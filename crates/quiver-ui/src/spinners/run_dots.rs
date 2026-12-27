use std::time::Duration;

use gpui::{App, ElementId, Window};

use crate::motion::repeated::Repeated;
use crate::spinners::dot_grid::Dots;
use crate::spinners::glyph_dots::running_dots;
use crate::spinners::stepped_time::stepped_time;

pub(crate) fn run_dots(
    id: ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Dots {
    if !Repeated::RunningDots.goes_on(cx) {
        return running_dots(Duration::ZERO);
    }
    running_dots(stepped_time(Repeated::RunningDots, id, window, cx))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::prelude::*;
    use gpui::{div, Context, TestAppContext};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;
    use crate::spinners::spinner_clock::STEP;

    struct Run {
        drawn: Rc<RefCell<Vec<Dots>>>,
    }

    impl Render for Run {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let dots = run_dots("run".into(), window, cx);
            self.drawn.borrow_mut().push(dots);
            div()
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
