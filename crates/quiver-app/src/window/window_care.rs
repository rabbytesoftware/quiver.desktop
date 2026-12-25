use std::rc::Rc;

use gpui::{Context, Subscription, Window};
use quiver_platform::behind_windows::Glass;
use quiver_platform::placement::SavedWindow;
use quiver_platform::presence::Comeback;
use quiver_ui::{ActiveQuiver as _, QuiverTheme};

use super::backing::background_of;
use super::blur::blur_behind;
use super::placing::{after, Standing};
use super::{Behind, WindowMemory, WindowPlan};
use crate::services::tone_of;

pub(super) struct WindowCare {
    memory: WindowMemory,
    place: Option<SavedWindow>,
    _watching: [Subscription; 3],
}

impl WindowCare {
    pub fn new(
        plan: WindowPlan,
        standing: Rc<Standing>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let WindowPlan {
            memory,
            mut backing,
            pages,
            on_comeback,
            ..
        } = plan;
        let mut tone = tone_of(cx.quiver().mode);
        blur_behind(window, backing, tone);
        let mut scale = window.scale_factor();
        let on_focus = on_comeback.clone();
        let focused = cx.observe_window_activation(window, move |_, window, cx| {
            if window.is_window_active() {
                Behind::hear(Glass::now(), cx);
                on_focus(Comeback::Focused);
            }
        });
        let moved = cx.observe_window_bounds(window, move |care, window, cx| {
            let origin = standing.origin(window);
            care.place = after(care.place.take(), origin, window, cx);
            on_comeback(Comeback::InSight);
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
            let worn = (tone_of(cx.quiver().mode), cx.quiver().backing);
            if (tone, backing) == worn {
                return;
            }
            if backing != worn.1 {
                window.set_background_appearance(background_of(worn.1));
            }
            (tone, backing) = worn;
            blur_behind(window, backing, tone);
        });
        Self {
            place: memory.read(),
            memory,
            _watching: [focused, moved, recoloured],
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
    use std::cell::{Cell, RefCell};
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
            on_comeback: Rc::new(|_| {}),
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
                cx.new(|cx| {
                    WindowCare::new(plan_with(&memory), Rc::new(Standing::nowhere()), window, cx)
                })
            })
            .unwrap();
        cx.run_until_parked();
        let before = times.get();

        cx.update(|cx| wear(cx, Mode::Dark));
        cx.run_until_parked();

        assert_eq!(times.get(), before + 1);
    }

    #[gpui::test]
    fn every_change_of_focus_or_size_is_told_and_a_new_focus_by_its_name(cx: &mut TestAppContext) {
        use Comeback::{Focused, InSight};
        cx.update(|cx| wear(cx, Mode::Light));
        let memory = WindowMemory::of_main(Arc::new(InMemoryKeyValueStore::default()));
        let told = Rc::new(RefCell::new(Vec::new()));
        let telling = told.clone();
        let plan = WindowPlan {
            on_comeback: Rc::new(move |comeback| telling.borrow_mut().push(comeback)),
            ..plan_with(&memory)
        };
        let other = cx.add_window(|_, _| Empty);
        let window = cx.add_window(|_, _| Empty);
        let _care = window
            .update(cx, |_, window, cx| {
                cx.new(|cx| WindowCare::new(plan, Rc::new(Standing::nowhere()), window, cx))
            })
            .unwrap();
        cx.run_until_parked();
        for (forward, wanted) in [
            (window, [Focused, InSight].as_slice()),
            (other, &[InSight]),
            (window, &[Focused, InSight]),
        ] {
            forward
                .update(cx, |_, window, _| window.activate_window())
                .unwrap();
            cx.run_until_parked();
            assert_eq!(told.take(), wanted);
        }

        let visual = VisualTestContext::from_window(window.into(), cx);
        visual.simulate_resize(size(px(1000.0), px(700.0)));
        assert_eq!(told.take(), [InSight]);
    }

    #[gpui::test]
    fn a_window_remembers_the_size_it_had(cx: &mut TestAppContext) {
        cx.update(|cx| wear(cx, Mode::Light));
        let memory = WindowMemory::of_main(Arc::new(InMemoryKeyValueStore::default()));
        let window = cx.add_window(|_, _| Empty);
        let care = window
            .update(cx, |_, window, cx| {
                cx.new(|cx| {
                    WindowCare::new(plan_with(&memory), Rc::new(Standing::nowhere()), window, cx)
                })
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
