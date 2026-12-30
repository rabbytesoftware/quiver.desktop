use std::collections::{HashMap, HashSet};

use gpui::{AnyWindowHandle, App, Global, Window, WindowId};

use super::leaving::Leaving;
use super::tended_window::TendedWindow;
use super::ClosedBy;
use crate::services::PagesGone;
#[cfg(target_os = "linux")]
use crate::services::X11Windows;

#[derive(Default)]
struct OpenWindows {
    tended: HashMap<WindowId, TendedWindow>,
    leaving: HashSet<WindowId>,
}

impl Global for OpenWindows {}

pub(in super::super) fn tend(
    tended: TendedWindow,
    window: &Window,
    cx: &mut App,
) {
    let id = tended.window.window_id();
    cx.default_global::<OpenWindows>().tended.insert(id, tended);
    window.on_window_should_close(cx, |window, cx| {
        let_go(window, ClosedBy::Person, cx) == Leaving::Now
    });
}

pub fn close_window(
    window: &mut Window,
    by: ClosedBy,
    cx: &mut App,
) {
    if let_go(window, by, cx) == Leaving::Now {
        window.remove_window();
    }
}

fn let_go(
    window: &mut Window,
    by: ClosedBy,
    cx: &mut App,
) -> Leaving {
    let id = window.window_handle().window_id();
    quiver_ui::end_alert(id, cx);
    if is_leaving(id, cx) {
        return Leaving::OnceItsPageIsGone;
    }
    let Some(tended) = cx.default_global::<OpenWindows>().tended.remove(&id) else {
        return Leaving::Now;
    };
    tended.care.read(cx).remember();
    let Some(page_gone) = (tended.on_close)(by, cx) else {
        return Leaving::Now;
    };
    cx.default_global::<OpenWindows>().leaving.insert(id);
    hide(id, cx);
    remove_after(page_gone, window, cx);
    Leaving::OnceItsPageIsGone
}

pub(in super::super) fn is_leaving(
    window: WindowId,
    cx: &App,
) -> bool {
    cx.try_global::<OpenWindows>()
        .is_some_and(|open| open.leaving.contains(&window))
}

fn remove_after(
    page_gone: PagesGone,
    window: &Window,
    cx: &App,
) {
    window
        .spawn(cx, async move |cx| {
            page_gone.await;
            cx.update(|window, _| window.remove_window()).ok();
        })
        .detach();
}

#[cfg(target_os = "linux")]
fn hide(
    window: WindowId,
    cx: &App,
) {
    let hidden = X11Windows::of(window, cx).map(quiver_platform::linux::hide_window);
    if let Some(Err(error)) = hidden {
        log::warn!("a window that closes is seen until its page is gone: {error}");
    }
}

#[cfg(not(target_os = "linux"))]
fn hide(
    _: WindowId,
    _: &App,
) {
}

pub(in super::super) fn close_all_but(
    main: AnyWindowHandle,
    cx: &mut App,
) {
    for tended in all(cx).into_iter().filter(|open| open.window != main) {
        tended
            .window
            .update(cx, |_, window, cx| {
                close_window(window, ClosedBy::Quiver, cx);
            })
            .ok();
    }
}

pub(super) fn close_all(cx: &mut App) {
    for window in cx.windows() {
        window
            .update(cx, |_, window, cx| {
                close_window(window, ClosedBy::Quiver, cx);
            })
            .ok();
    }
}

pub(in super::super) fn remember_all(cx: &mut App) {
    for tended in all(cx) {
        tended.care.read(cx).remember();
    }
}

pub(in super::super) fn forget_closed(cx: &mut App) {
    let open: Vec<WindowId> = cx
        .windows()
        .iter()
        .map(|window| window.window_id())
        .collect();
    let known = cx.default_global::<OpenWindows>();
    known.tended.retain(|id, _| open.contains(id));
    known.leaving.retain(|id| open.contains(id));
}

fn all(cx: &mut App) -> Vec<TendedWindow> {
    cx.default_global::<OpenWindows>()
        .tended
        .values()
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    use gpui::{px, size, AppContext as _, Empty, TestAppContext, VisualTestContext};
    use quiver_platform::window::ARROW_WINDOW;
    use quiver_state::persistence::InMemoryKeyValueStore;
    use quiver_theme::gradient::Backing;
    use quiver_theme::Mode;
    use tokio::sync::oneshot;

    use super::*;
    use crate::window::placing::Standing;
    use crate::window::testing::wear;
    use crate::window::window_care::WindowCare;
    use crate::window::{WindowMemory, WindowPlan, ARROW_HEADER};

    #[derive(Default)]
    struct Setup {
        store: Arc<InMemoryKeyValueStore>,
        closed: Rc<RefCell<Vec<(&'static str, ClosedBy)>>>,
        page: Rc<RefCell<Option<oneshot::Receiver<()>>>>,
    }

    impl Setup {
        fn memory(
            &self,
            name: &str,
        ) -> WindowMemory {
            WindowMemory::of_arrow(self.store.clone(), name)
        }

        fn open(
            &self,
            cx: &mut TestAppContext,
            name: &'static str,
        ) -> AnyWindowHandle {
            cx.update(|cx| wear(cx, Mode::Light));
            let window: AnyWindowHandle = cx.add_window(|_, _| Empty).into();
            let plan = WindowPlan {
                spec: &ARROW_WINDOW,
                title: name.to_owned(),
                header: ARROW_HEADER,
                memory: self.memory(name),
                backing: Backing::Opaque,
                pages: None,
                on_comeback: Rc::new(|_| {}),
            };
            let (closed, page) = (self.closed.clone(), self.page.clone());
            window
                .update(cx, |_, shown, cx| {
                    let care = cx.new(|cx| {
                        let standing = Rc::new(Standing::nowhere());
                        WindowCare::new(plan, standing, shown, cx)
                    });
                    let on_close = Rc::new(move |by, _: &mut App| -> Option<PagesGone> {
                        closed.borrow_mut().push((name, by));
                        let page = page.take()?;
                        Some(Box::pin(async move {
                            page.await.ok();
                        }))
                    });
                    let tended = TendedWindow {
                        window,
                        care,
                        on_close,
                    };
                    tend(tended, shown, cx);
                })
                .unwrap();
            window
        }

        fn closed(&self) -> Vec<(&'static str, ClosedBy)> {
            self.closed.take()
        }
    }

    #[gpui::test]
    fn the_shortcut_and_the_button_close_a_window_the_same_way(cx: &mut TestAppContext) {
        let setup = Setup::default();
        let window = setup.open(cx, "doom");
        window
            .update(cx, |_, window, cx| {
                close_window(window, ClosedBy::Person, cx);
            })
            .unwrap();
        assert_eq!(setup.closed(), [("doom", ClosedBy::Person)]);
        assert!(cx.windows().is_empty());

        let window = setup.open(cx, "doom");
        assert!(VisualTestContext::from_window(window, cx).simulate_close());
        assert_eq!(setup.closed(), [("doom", ClosedBy::Person)]);
    }

    #[gpui::test]
    fn a_window_goes_after_its_page_and_nothing_waits_for_that(cx: &mut TestAppContext) {
        let setup = Setup::default();
        let main = setup.open(cx, "main");
        for by in [ClosedBy::Person, ClosedBy::Quiver] {
            let window = setup.open(cx, "doom");
            let (gone, page) = oneshot::channel();
            setup.page.replace(Some(page));
            if by == ClosedBy::Person {
                assert!(!VisualTestContext::from_window(window, cx).simulate_close());
            }
            cx.update(|cx| close_all_but(main, cx));
            cx.run_until_parked();
            cx.update(|cx| close_window_of(window, cx));
            assert_eq!(setup.closed(), [("doom", by)]);
            assert!(cx.windows() == [main, window]);
            assert!(cx.update(|cx| is_leaving(window.window_id(), cx)));

            gone.send(()).unwrap();
            cx.run_until_parked();
            assert!(cx.windows() == [main]);
        }
    }

    fn close_window_of(
        window: AnyWindowHandle,
        cx: &mut App,
    ) {
        window
            .update(cx, |_, window, cx| {
                close_window(window, ClosedBy::Quiver, cx);
            })
            .unwrap();
    }

    #[gpui::test]
    fn quiver_closes_every_window_but_the_main_one(cx: &mut TestAppContext) {
        let setup = Setup::default();
        let main = setup.open(cx, "main");
        setup.open(cx, "doom");
        cx.update(|cx| close_all_but(main, cx));
        assert_eq!(setup.closed(), [("doom", ClosedBy::Quiver)]);
        assert!(cx.windows() == [main]);
    }

    #[gpui::test]
    fn a_window_s_size_is_kept_when_it_closes_and_when_quiver_quits(cx: &mut TestAppContext) {
        let setup = Setup::default();
        let window = setup.open(cx, "doom");
        let widths = |setup: &Setup| setup.memory("doom").read().map(|kept| kept.frame.width);
        let visual = VisualTestContext::from_window(window, cx);

        visual.simulate_resize(size(px(1000.0), px(700.0)));
        cx.update(remember_all);
        assert_eq!(widths(&setup), Some(1000.0));

        visual.simulate_resize(size(px(900.0), px(650.0)));
        window
            .update(cx, |_, window, cx| {
                close_window(window, ClosedBy::Person, cx);
            })
            .unwrap();
        assert_eq!(widths(&setup), Some(900.0));
    }
}
