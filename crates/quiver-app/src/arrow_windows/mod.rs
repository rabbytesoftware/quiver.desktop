mod arrow_view;
mod deps;
mod hosting;
mod own_window;
mod telling;
#[cfg(test)]
mod testing;
mod unsaved_file;
mod unsaved_files;
mod window_header;

use std::collections::HashMap;

use gpui::{AnyView, AnyWindowHandle, App, AppContext as _, Global, Window};
use quiver_platform::window::ARROW_WINDOW;

use crate::services::{Error, PagesGone, WindowEvent};
use crate::window::{close_window, open_window, ClosedBy, WindowMemory, WindowPlan, ARROW_HEADER};
use arrow_view::ArrowView;
pub use deps::{FindParent, OwnWindowsDeps};
pub use hosting::host_arrows;
use own_window::OwnWindow;
use unsaved_files::UnsavedFiles;

pub struct OwnWindows {
    deps: OwnWindowsDeps,
    open: HashMap<String, OwnWindow>,
}

impl Global for OwnWindows {}

impl OwnWindows {
    pub fn install(
        deps: OwnWindowsDeps,
        cx: &mut App,
    ) {
        let mut events = deps.windows.subscribe();
        cx.spawn(async move |cx| {
            while let Some(event) = events.recv().await {
                cx.update(|cx| Self::hear(event, cx)).ok();
            }
        })
        .detach();
        cx.set_global(Self {
            deps,
            open: HashMap::new(),
        });
    }

    pub fn open(
        cx: &mut App,
        host: &str,
        arrow: &str,
        title: &str,
        header: impl FnOnce(&mut Window, &mut App) -> AnyView,
        on_failure: impl FnOnce(&mut App) + 'static,
    ) {
        if Self::bring_forward(cx, arrow) {
            return;
        }
        let deps = cx.global::<Self>().deps.clone();
        let window = match open_for(&deps, arrow, title, header, cx) {
            Ok(window) => window,
            Err(error) => {
                log::error!("could not open a window for {arrow}: {error}");
                return on_failure(cx);
            }
        };
        let own = OwnWindow {
            window,
            unsaved: UnsavedFiles::default(),
            on_failure: Box::new(on_failure),
        };
        cx.global_mut::<Self>().open.insert(arrow.to_owned(), own);
        let parent = window
            .update(cx, |_, window, cx| (deps.find_parent)(window, cx))
            .ok()
            .flatten();
        let shown = parent
            .ok_or_else(|| Error::Page("the arrow's window has no handle".to_owned()))
            .and_then(|parent| deps.windows.open_in(host, arrow, title, parent));
        if let Err(error) = shown {
            log::error!("could not show {arrow} in its window: {error}");
            Self::failed(arrow, cx);
        }
    }

    pub fn bring_forward(
        cx: &mut App,
        arrow: &str,
    ) -> bool {
        let Some(window) = cx.global::<Self>().open.get(arrow).map(|own| own.window) else {
            return false;
        };
        window
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    }

    pub fn close(
        cx: &mut App,
        arrow: &str,
    ) {
        if let Some(own) = Self::take(arrow, cx) {
            close_by(own.window, ClosedBy::Quiver, cx);
        }
    }

    pub fn reload(
        cx: &App,
        arrow: &str,
    ) {
        cx.global::<Self>().deps.windows.reload(arrow);
    }

    fn hear(
        event: WindowEvent,
        cx: &mut App,
    ) {
        match event {
            WindowEvent::Failed { namespace } => Self::failed(&namespace, cx),
            WindowEvent::Closed { namespace } => Self::closed_itself(&namespace, cx),
            WindowEvent::NotSaved { namespace, name } => {
                Self::not_saved(&namespace, name, cx);
            }
        }
    }

    fn failed(
        arrow: &str,
        cx: &mut App,
    ) {
        let Some(own) = Self::take(arrow, cx) else {
            return;
        };
        close_by(own.window, ClosedBy::Quiver, cx);
        (own.on_failure)(cx);
    }

    fn closed_itself(
        arrow: &str,
        cx: &mut App,
    ) {
        let open = &cx.global::<Self>().open;
        if let Some(window) = open.get(arrow).map(|own| own.window) {
            close_by(window, ClosedBy::Person, cx);
        }
    }

    fn leaves(
        deps: &OwnWindowsDeps,
        arrow: &str,
        by: ClosedBy,
        cx: &mut App,
    ) -> Option<PagesGone> {
        deps.windows.stop(arrow);
        let page_gone = (deps.page_gone)();
        Self::take(arrow, cx);
        if by == ClosedBy::Person {
            (deps.closed_by_person)(arrow, cx);
        }
        page_gone
    }
}

fn close_by(
    window: AnyWindowHandle,
    by: ClosedBy,
    cx: &mut App,
) {
    window
        .update(cx, |_, window, cx| close_window(window, by, cx))
        .ok();
}

fn open_for(
    deps: &OwnWindowsDeps,
    arrow: &str,
    title: &str,
    header: impl FnOnce(&mut Window, &mut App) -> AnyView,
    cx: &mut App,
) -> anyhow::Result<AnyWindowHandle> {
    let plan = WindowPlan {
        spec: &ARROW_WINDOW,
        title: title.to_owned(),
        header: ARROW_HEADER,
        memory: WindowMemory::of_arrow(deps.store.clone(), arrow),
        backing: deps.backing,
        pages: deps.pages.clone(),
        on_comeback: deps.on_comeback.clone(),
    };
    let (closing, closed) = (deps.clone(), arrow.to_owned());
    let (windows, shown) = (deps.windows.clone(), arrow.to_owned());
    open_window(
        plan,
        cx,
        move |by, cx| OwnWindows::leaves(&closing, &closed, by, cx),
        |window, cx| {
            let header = header(window, cx);
            cx.new(|cx| ArrowView::new(windows, shown, header, window, cx))
        },
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    use gpui::prelude::*;
    use gpui::{div, TestAppContext, VisualTestContext};
    use quiver_arrow_host::{HostToWindow, WindowToHost};
    use quiver_state::persistence::InMemoryKeyValueStore;
    use quiver_theme::gradient::Backing;
    use quiver_theme::Mode;
    use quiver_ui::{AlertNotice, AlertSight};
    use tokio::sync::mpsc::UnboundedReceiver;

    use super::testing::{fake_windows, FakeLauncher};
    use super::*;
    use crate::menu::{CloseWindow, ReloadPage};
    use crate::services::ParentHandle;
    use crate::views::alert_in_hand::AlertInHand;
    use crate::window::testing::wear;

    struct OneButton;

    impl Render for OneButton {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            div().id("button").tab_index(0)
        }
    }

    fn notice(name: &str) -> AlertNotice {
        AlertNotice {
            line: format!("not saved {name}").into(),
            agree: "OK".into(),
        }
    }

    const DOOM: &str = "github.com/id/doom";
    const NAME: &str = "DOOM";

    struct Setup {
        launcher: Arc<FakeLauncher>,
        seen: Rc<RefCell<Vec<String>>>,
        runtime: tokio::runtime::Runtime,
        events: UnboundedReceiver<WindowEvent>,
    }

    impl Setup {
        fn new(cx: &mut TestAppContext) -> Self {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .unwrap();
            let (windows, launcher) = fake_windows();
            let seen = Rc::new(RefCell::new(Vec::new()));
            let (waited, stopped, told) = (seen.clone(), seen.clone(), seen.clone());
            let deps = OwnWindowsDeps {
                windows: windows.clone(),
                pages: None,
                store: Arc::new(InMemoryKeyValueStore::default()),
                backing: Backing::Opaque,
                on_comeback: Rc::new(|_| {}),
                find_parent: Rc::new(|_, _| Some(ParentHandle::nowhere())),
                page_gone: Rc::new(move || {
                    waited.borrow_mut().push("page gone".to_owned());
                    None
                }),
                not_saved: Rc::new(move |name, _| {
                    told.borrow_mut().push(format!("not saved {name}"))
                }),
                not_saved_line: Rc::new(|file, _| file.unwrap_or("a file").to_owned()),
                not_saved_notice: Rc::new(|name, _| notice(name)),
                closed_by_person: Rc::new(move |arrow, _| {
                    stopped.borrow_mut().push(format!("stop {arrow}"))
                }),
            };
            cx.update(|cx| {
                wear(cx, Mode::Light);
                crate::menu::install(cx);
                OwnWindows::install(deps, cx);
            });
            Self {
                events: windows.subscribe(),
                launcher,
                seen,
                runtime,
            }
        }

        fn open(
            &self,
            cx: &mut TestAppContext,
        ) -> AnyWindowHandle {
            let _in_runtime = self.runtime.enter();
            let failed = self.seen.clone();
            cx.update(|cx| {
                let header = |_: &mut Window, cx: &mut App| cx.new(|_| OneButton).into();
                OwnWindows::open(cx, "local", DOOM, NAME, header, move |_| {
                    failed.borrow_mut().push("failed".to_owned());
                });
            });
            cx.windows()[0]
        }

        fn page_says(
            &mut self,
            message: WindowToHost,
            cx: &mut TestAppContext,
        ) {
            self.launcher.page_says(message);
            self.runtime.block_on(self.events.recv());
            cx.run_until_parked();
        }

        fn page_did_not_save(
            &mut self,
            name: &str,
            cx: &mut TestAppContext,
        ) {
            let name = Some(name.to_owned());
            self.page_says(WindowToHost::NotSaved { name }, cx);
        }
    }

    #[gpui::test]
    fn an_arrow_opens_in_a_window_of_its_own_that_has_the_keyboard(cx: &mut TestAppContext) {
        let setup = Setup::new(cx);
        setup.open(cx);

        assert_eq!(setup.launcher.titles(), [NAME]);
        let told = setup.launcher.told();
        assert_eq!(told.first(), Some(&HostToWindow::Focus));
    }

    #[gpui::test]
    fn opening_it_again_brings_the_same_window_forward(cx: &mut TestAppContext) {
        let setup = Setup::new(cx);
        let window = setup.open(cx);
        assert!(setup.open(cx) == window);
        assert_eq!(cx.windows().len(), 1);
        assert_eq!(setup.launcher.titles(), [NAME]);
    }

    #[gpui::test]
    fn its_close_button_and_the_shortcut_both_stop_the_arrow_once_its_page_is_gone(
        cx: &mut TestAppContext
    ) {
        let setup = Setup::new(cx);
        let stopped = ["page gone".to_owned(), format!("stop {DOOM}")];

        let window = setup.open(cx);
        assert!(VisualTestContext::from_window(window, cx).simulate_close());
        assert_eq!(setup.seen.take(), stopped);
        window
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();

        let window = setup.open(cx);
        cx.dispatch_action(window, CloseWindow);
        assert_eq!(setup.seen.take(), stopped);
        assert!(cx.windows().is_empty());
    }

    #[gpui::test]
    fn quiver_closing_the_window_itself_stops_no_arrow(cx: &mut TestAppContext) {
        let setup = Setup::new(cx);
        setup.open(cx);
        cx.update(|cx| OwnWindows::close(cx, DOOM));
        assert_eq!(setup.seen.take(), ["page gone"]);
        assert!(cx.windows().is_empty());
    }

    #[gpui::test]
    fn a_page_that_cannot_be_made_is_a_start_that_failed_and_no_stop(cx: &mut TestAppContext) {
        let mut setup = Setup::new(cx);
        setup.open(cx);
        setup.page_says(WindowToHost::Failed, cx);
        assert_eq!(setup.seen.take(), ["page gone", "failed"]);
        assert!(cx.windows().is_empty());
    }

    #[gpui::test]
    fn files_that_were_not_saved_are_told_one_after_the_other_in_the_window(
        cx: &mut TestAppContext
    ) {
        let mut setup = Setup::new(cx);
        let alert = cx.update(AlertInHand::install);
        let window = setup.open(cx);
        for name in ["a.txt", "b.txt", "a.txt"] {
            setup.page_did_not_save(name, cx);
        }
        let shown = &mut VisualTestContext::from_window(window, cx);
        for name in ["a.txt", "b.txt"] {
            assert_eq!(alert.notice(), Some(notice(name)));
            alert.sight(AlertSight::Seen, shown);
        }
        assert_eq!(alert.notice(), None);
        assert_eq!(setup.seen.take(), Vec::<String>::new());
        assert_eq!(shown.windows().len(), 1);
    }

    #[gpui::test]
    fn the_page_gets_the_keyboard_back_when_the_last_alert_of_its_window_ends(
        cx: &mut TestAppContext
    ) {
        let mut setup = Setup::new(cx);
        let alert = cx.update(AlertInHand::install);
        let window = setup.open(cx);
        setup.launcher.told();
        for is_active in [true, false] {
            for name in ["a.txt", "b.txt"] {
                setup.page_did_not_save(name, cx);
            }
            let shown = &mut VisualTestContext::from_window(window, cx);
            if is_active {
                shown.update(|window, _| window.activate_window());
            } else {
                shown.deactivate_window();
            }
            shown.run_until_parked();
            alert.sight(AlertSight::Seen, shown);
            assert_eq!(setup.launcher.told(), []);
            alert.sight(AlertSight::Seen, shown);
            let wanted = if is_active {
                vec![HostToWindow::Focus]
            } else {
                vec![]
            };
            assert_eq!(setup.launcher.told(), wanted);
        }
    }

    #[gpui::test]
    fn what_no_alert_shows_is_told_in_the_main_window(cx: &mut TestAppContext) {
        let mut setup = Setup::new(cx);
        let window = setup.open(cx);
        setup.page_did_not_save("a.txt", cx);
        assert_eq!(setup.seen.take(), ["not saved a.txt"]);

        let alert = cx.update(AlertInHand::install);
        for name in ["b.txt", "c.txt"] {
            setup.page_did_not_save(name, cx);
        }
        let shown = &mut VisualTestContext::from_window(window, cx);
        alert.sight(AlertSight::NotShown, shown);
        assert_eq!(setup.seen.take(), ["not saved b.txt"]);
        assert_eq!(alert.notice(), Some(notice("c.txt")));
    }

    #[gpui::test]
    fn what_nobody_has_seen_when_the_window_goes_is_told_in_the_main_window(
        cx: &mut TestAppContext
    ) {
        let mut setup = Setup::new(cx);
        let alert = cx.update(AlertInHand::install);
        setup.open(cx);
        for name in ["a.txt", "b.txt"] {
            setup.page_did_not_save(name, cx);
        }
        assert_eq!(alert.notice(), Some(notice("a.txt")));
        cx.update(|cx| OwnWindows::close(cx, DOOM));
        let told = ["not saved a.txt", "not saved b.txt", "page gone"];
        assert_eq!(setup.seen.take(), told);
        assert_eq!(alert.notice(), None);

        cx.update(|cx| OwnWindows::not_saved(DOOM, Some("c.txt".to_owned()), cx));
        assert_eq!(setup.seen.take(), ["not saved c.txt"]);
    }

    #[gpui::test]
    fn a_page_that_closes_itself_closes_its_window_as_the_person_would(cx: &mut TestAppContext) {
        let mut setup = Setup::new(cx);
        setup.open(cx);
        setup.page_says(WindowToHost::Closed, cx);
        assert_eq!(
            setup.seen.take(),
            ["page gone".to_owned(), format!("stop {DOOM}")]
        );
        assert!(cx.windows().is_empty());
    }

    #[gpui::test]
    fn reload_reaches_the_page_of_that_window(cx: &mut TestAppContext) {
        let setup = Setup::new(cx);
        let window = setup.open(cx);
        setup.launcher.told();
        cx.dispatch_action(window, ReloadPage);
        assert!(setup.launcher.told().contains(&HostToWindow::Reload));
    }

    #[gpui::test]
    fn tab_belongs_to_the_page_and_not_to_the_buttons_above_it(cx: &mut TestAppContext) {
        let setup = Setup::new(cx);
        let window = setup.open(cx);
        let cx = &mut VisualTestContext::from_window(window, cx);
        cx.run_until_parked();
        for keys in ["tab", "shift-tab"] {
            cx.update(|window, _| window.blur());
            cx.run_until_parked();
            let before = cx.update(|window, cx| window.focused(cx));
            assert!(before.is_some(), "the window keeps the keyboard");
            setup.launcher.told();
            cx.simulate_keystrokes(keys);
            assert_eq!(setup.launcher.told(), [HostToWindow::Focus], "{keys}");
            assert_eq!(cx.update(|window, cx| window.focused(cx)), before);
        }
    }
}
