use gpui::{App, ElementId, Hsla, IntoElement, RenderOnce, Window};

use crate::spinners::dot_grid::dot_grid;
use crate::spinners::playback::Playback;

const DEFAULT_SIZE: f32 = 16.0;

#[derive(IntoElement)]
pub struct FlickerSpinner {
    id: ElementId,
    size: f32,
    color: Option<Hsla>,
}

impl FlickerSpinner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: DEFAULT_SIZE,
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

impl RenderOnce for FlickerSpinner {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let playback = window.use_keyed_state(self.id, cx, |_, cx| Playback::start(cx));
        let dots = playback.update(cx, Playback::frame);
        dot_grid(dots, self.size, self.color)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use gpui::prelude::*;
    use gpui::{div, Context, TestAppContext};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;
    use crate::spinners::spinner_clock::STEP;

    const JUST_BEFORE: Duration = Duration::from_millis(1);

    struct Host {
        draws: Rc<Cell<usize>>,
        second: bool,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            self.draws.set(self.draws.get() + 1);
            let second = self.second.then(|| FlickerSpinner::new("second"));
            div().child(FlickerSpinner::new("first")).children(second)
        }
    }

    fn host(draws: &Rc<Cell<usize>>) -> Host {
        Host {
            draws: Rc::clone(draws),
            second: false,
        }
    }

    #[gpui::test]
    fn a_spinner_asks_for_a_frame_only_at_its_steps(cx: &mut TestAppContext) {
        let draws = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| host(&draws));
        let settled = draws.get();
        cx.executor().advance_clock(STEP - JUST_BEFORE);
        assert_eq!(draws.get(), settled);
        cx.executor().advance_clock(JUST_BEFORE);
        assert_eq!(draws.get(), settled + 1);
    }

    #[gpui::test]
    fn a_spinner_goes_on_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        cx.update(|cx| WantedMotion::Reduced.install(cx));
        let draws = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| host(&draws));
        let settled = draws.get();
        cx.executor().advance_clock(STEP);
        assert_eq!(draws.get(), settled + 1);
    }

    #[gpui::test]
    fn spinners_started_apart_step_together(cx: &mut TestAppContext) {
        let draws = Rc::new(Cell::new(0));
        let (host, cx) = cx.add_window_view(|_, _| host(&draws));
        cx.executor().advance_clock(STEP / 2);
        host.update(cx, |host, cx| {
            host.second = true;
            cx.notify();
        });
        cx.run_until_parked();
        let settled = draws.get();
        cx.executor().advance_clock(STEP);
        assert_eq!(draws.get(), settled + 1);
    }
}
