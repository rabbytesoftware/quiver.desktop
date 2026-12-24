use gpui::{Context, Subscription, Window};
use quiver_platform::placement::SavedWindow;
use quiver_ui::{ActiveQuiver as _, QuiverTheme};

use super::blur::blur_behind;
use super::placing::after;
use super::{WindowMemory, WindowPlan};
use crate::services::tone_of;

pub(super) struct WindowCare {
    memory: WindowMemory,
    place: Option<SavedWindow>,
    _watching: [Subscription; 3],
}

impl WindowCare {
    pub fn new(
        plan: WindowPlan,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let WindowPlan {
            memory,
            backing,
            pages,
            on_shown,
            ..
        } = plan;
        let mut tone = tone_of(cx.quiver().mode);
        blur_behind(window, backing, tone);
        let mut scale = window.scale_factor();
        let moved = cx.observe_window_bounds(window, move |care, window, cx| {
            care.place = after(care.place.take(), window, cx);
            if scale == window.scale_factor() {
                return;
            }
            scale = window.scale_factor();
            if let Some(pages) = &pages {
                pages.rescaled(window);
            }
        });
        let recoloured = cx.observe_global_in::<QuiverTheme>(window, move |_, window, cx| {
            window.refresh();
            if tone == tone_of(cx.quiver().mode) {
                return;
            }
            tone = tone_of(cx.quiver().mode);
            blur_behind(window, backing, tone);
        });
        let shown = cx.observe_window_activation(window, move |_, window, _| {
            if window.is_window_active() {
                on_shown();
            }
        });
        Self {
            place: memory.read(),
            memory,
            _watching: [moved, recoloured, shown],
        }
    }

    pub fn remember(&self) {
        if let Some(place) = &self.place {
            self.memory.write(place);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::Arc;

    use gpui::{
        px, size, AppContext as _, Empty, IntoElement, Render, TestAppContext, VisualTestContext,
    };
    use quiver_platform::placement::{Frame, SavedWindow};
    use quiver_platform::window::ARROW_WINDOW;
    use quiver_state::persistence::InMemoryKeyValueStore;
    use quiver_theme::gradient::Backing;
    use quiver_theme::Mode;

    use super::*;
    use crate::window::testing::wear;
    use crate::window::ARROW_HEADER;

    struct Painted(Rc<Cell<usize>>);

    impl Render for Painted {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            self.0.set(self.0.get() + 1);
            Empty
        }
    }

    fn plan_with(memory: &WindowMemory) -> WindowPlan {
        WindowPlan {
            spec: &ARROW_WINDOW,
            title: String::new(),
            header: ARROW_HEADER,
            memory: memory.clone(),
            backing: Backing::Opaque,
            pages: None,
            on_shown: Rc::new(|| {}),
        }
    }

    #[gpui::test]
    fn a_window_paints_again_in_new_colours(cx: &mut TestAppContext) {
        cx.update(|cx| wear(cx, Mode::Light));
        let memory = WindowMemory::of_main(Arc::new(InMemoryKeyValueStore::default()));
        let times = Rc::new(Cell::new(0));
        let painted = times.clone();
        let window = cx.add_window(|_, _| Painted(painted));
        let _care = window
            .update(cx, |_, window, cx| {
                cx.new(|cx| WindowCare::new(plan_with(&memory), window, cx))
            })
            .unwrap();
        cx.run_until_parked();
        let before = times.get();

        cx.update(|cx| wear(cx, Mode::Dark));
        cx.run_until_parked();

        assert_eq!(times.get(), before + 1);
    }

    #[gpui::test]
    fn a_window_that_comes_forward_says_so_and_one_that_goes_back_does_not(
        cx: &mut TestAppContext
    ) {
        cx.update(|cx| wear(cx, Mode::Light));
        let memory = WindowMemory::of_main(Arc::new(InMemoryKeyValueStore::default()));
        let times = Rc::new(Cell::new(0));
        let shown = times.clone();
        let plan = WindowPlan {
            on_shown: Rc::new(move || shown.set(shown.get() + 1)),
            ..plan_with(&memory)
        };
        let other = cx.add_window(|_, _| Empty);
        let window = cx.add_window(|_, _| Empty);
        let _care = window
            .update(cx, |_, window, cx| {
                cx.new(|cx| WindowCare::new(plan, window, cx))
            })
            .unwrap();
        cx.run_until_parked();
        let mut counts = Vec::new();
        for forward in [window, other, window] {
            forward
                .update(cx, |_, window, _| window.activate_window())
                .unwrap();
            cx.run_until_parked();
            counts.push(times.get());
        }
        assert_eq!(counts, [1, 1, 2]);
    }

    #[gpui::test]
    fn a_window_remembers_the_size_it_had(cx: &mut TestAppContext) {
        cx.update(|cx| wear(cx, Mode::Light));
        let memory = WindowMemory::of_main(Arc::new(InMemoryKeyValueStore::default()));
        let window = cx.add_window(|_, _| Empty);
        let care = window
            .update(cx, |_, window, cx| {
                cx.new(|cx| WindowCare::new(plan_with(&memory), window, cx))
            })
            .unwrap();
        let visual = VisualTestContext::from_window(window.into(), cx);

        visual.simulate_resize(size(px(1000.0), px(700.0)));
        care.read_with(&visual, |care, _| care.remember());

        let SavedWindow {
            frame: Frame { width, height, .. },
            maximized,
            ..
        } = memory.read().unwrap();
        assert_eq!((width, height, maximized), (1000.0, 700.0, false));
    }
}
