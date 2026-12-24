mod arrow_view;
mod deps;
mod own_window;

use std::collections::HashMap;

use gpui::{AnyView, AnyWindowHandle, App, AppContext as _, Global, Window};
use quiver_platform::window::ARROW_WINDOW;

use crate::services::{Error, WindowEvent};
use crate::window::{close_window, open_window, ClosedBy, WindowMemory, WindowPlan, ARROW_HEADER};
use arrow_view::ArrowView;
pub use deps::{FindParent, OwnWindowsDeps};
use own_window::OwnWindow;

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
        arrow: &str,
        title: &str,
        header: impl FnOnce(&mut Window, &mut App) -> AnyView,
        on_failure: impl FnOnce(&mut App) + 'static,
    ) {
        if Self::bring_forward(cx, arrow) {
            return;
        }
        let deps = cx.global::<Self>().deps.clone();
        let find_parent = (deps.expect_window)();
        let window = match open_for(&deps, arrow, title, header, cx) {
            Ok(window) => window,
            Err(error) => {
                log::error!("could not open a window for {arrow}: {error}");
                return on_failure(cx);
            }
        };
        let own = OwnWindow {
            window,
            on_failure: Box::new(on_failure),
        };
        cx.global_mut::<Self>().open.insert(arrow.to_owned(), own);
        let parent = window
            .update(cx, |_, window, _| find_parent(window))
            .ok()
            .flatten();
        let shown = parent
            .ok_or_else(|| Error::Helper("the arrow's window has no handle".to_owned()))
            .and_then(|parent| deps.windows.open_in(arrow, title, parent));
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
        if let Some(own) = cx.global_mut::<Self>().open.remove(arrow) {
            close_by(own.window, ClosedBy::Quiver, cx);
        }
    }

    fn hear(
        event: WindowEvent,
        cx: &mut App,
    ) {
        match event {
            WindowEvent::Failed { namespace } => Self::failed(&namespace, cx),
            WindowEvent::Closed { namespace } => Self::closed_itself(&namespace, cx),
            WindowEvent::Evicted { .. } => {}
        }
    }

    fn failed(
        arrow: &str,
        cx: &mut App,
    ) {
        let Some(own) = cx.global_mut::<Self>().open.remove(arrow) else {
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

    fn gone(
        deps: &OwnWindowsDeps,
        arrow: &str,
        by: ClosedBy,
        cx: &mut App,
    ) {
        deps.windows.stop(arrow);
        (deps.wait_for_page_to_go)();
        cx.global_mut::<Self>().open.remove(arrow);
        if by == ClosedBy::Person {
            (deps.stop_arrow)(arrow);
        }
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
    };
    let (closing, closed) = (deps.clone(), arrow.to_owned());
    let (windows, shown) = (deps.windows.clone(), arrow.to_owned());
    open_window(
        plan,
        cx,
        move |by, cx| OwnWindows::gone(&closing, &closed, by, cx),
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
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use gpui::{Empty, TestAppContext, VisualTestContext};
    use quiver_arrow_host::{
        ArrowHosts, ArrowRequest, ArrowResponse, ArrowUpstream, HostToWindow, WindowToHost, WsRelay,
    };
    use quiver_state::persistence::InMemoryKeyValueStore;
    use quiver_theme::Mode;
    use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

    use super::*;
    use crate::menu::{CloseWindow, ReloadPage};
    use crate::services::{
        ArrowWindows, HelperArgs, HelperLauncher, HelperLink, PageHome, ParentHandle,
    };
    use crate::window::Backing;

    const DOOM: &str = "github.com/id/doom";
    const NAME: &str = "DOOM";

    #[derive(Default)]
    struct Launched {
        args: Vec<HelperArgs>,
        told: Vec<UnboundedReceiver<HostToWindow>>,
        pages: Vec<UnboundedSender<WindowToHost>>,
    }

    #[derive(Default)]
    struct FakeLauncher(Mutex<Launched>);

    impl FakeLauncher {
        fn homes(&self) -> Vec<PageHome> {
            let launched = self.0.lock().unwrap();
            launched.args.iter().map(|args| args.home.clone()).collect()
        }

        fn told(&self) -> Vec<HostToWindow> {
            let mut launched = self.0.lock().unwrap();
            std::iter::from_fn(|| launched.told[0].try_recv().ok())
                .filter(|message| !matches!(message, HostToWindow::Bounds(_)))
                .collect()
        }
    }

    impl HelperLauncher for FakeLauncher {
        fn launch(
            &self,
            args: &HelperArgs,
        ) -> crate::services::Result<HelperLink> {
            let (to_helper, told) = unbounded_channel();
            let (page, from_helper) = unbounded_channel();
            let mut launched = self.0.lock().unwrap();
            launched.args.push(args.clone());
            launched.told.push(told);
            launched.pages.push(page);
            Ok(HelperLink {
                to_helper,
                from_helper,
                guard: Box::new(()),
            })
        }
    }

    struct NoUpstream;

    #[async_trait]
    impl ArrowUpstream for NoUpstream {
        async fn request(
            &self,
            _: ArrowRequest,
        ) -> quiver_arrow_host::Result<ArrowResponse> {
            Err(quiver_arrow_host::Error::Upstream("unused".into()))
        }

        async fn open_ws(
            &self,
            _: &str,
        ) -> quiver_arrow_host::Result<Box<dyn WsRelay>> {
            Err(quiver_arrow_host::Error::Upstream("unused".into()))
        }
    }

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
            let launcher = Arc::new(FakeLauncher::default());
            let seen = Rc::new(RefCell::new(Vec::new()));
            let (waited, stopped) = (seen.clone(), seen.clone());
            let windows = ArrowWindows::new(
                launcher.clone(),
                Arc::new(ArrowHosts::new()),
                Arc::new(NoUpstream),
            );
            let deps = OwnWindowsDeps {
                windows: windows.clone(),
                pages: None,
                store: Arc::new(InMemoryKeyValueStore::default()),
                backing: Backing::Opaque,
                expect_window: Rc::new(|| Box::new(|window| Some(ParentHandle::nowhere(window)))),
                wait_for_page_to_go: Rc::new(move || {
                    waited.borrow_mut().push("page gone".to_owned())
                }),
                stop_arrow: Rc::new(move |arrow| {
                    stopped.borrow_mut().push(format!("stop {arrow}"))
                }),
            };
            cx.update(|cx| {
                quiver_ui::install(cx, Mode::Light);
                crate::menu::install(cx);
                OwnWindows::install(deps, cx);
            });
            Self {
                launcher,
                seen,
                runtime,
                events: windows.subscribe(),
            }
        }

        fn open(
            &self,
            cx: &mut TestAppContext,
        ) -> AnyWindowHandle {
            let _in_runtime = self.runtime.enter();
            let failed = self.seen.clone();
            cx.update(|cx| {
                let header = |_: &mut Window, cx: &mut App| cx.new(|_| Empty).into();
                OwnWindows::open(cx, DOOM, NAME, header, move |_| {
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
            self.launcher.0.lock().unwrap().pages[0]
                .send(message)
                .unwrap();
            self.runtime.block_on(self.events.recv());
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn an_arrow_opens_in_a_window_of_its_own_that_has_the_keyboard(cx: &mut TestAppContext) {
        let setup = Setup::new(cx);
        setup.open(cx);

        let homes = setup.launcher.homes();
        assert!(matches!(homes.as_slice(), [PageHome::Own(_)]));
        let told = setup.launcher.told();
        let first = [HostToWindow::Visible { visible: true }, HostToWindow::Focus];
        assert_eq!(told[..first.len()], first);
    }

    #[gpui::test]
    fn opening_it_again_brings_the_same_window_forward(cx: &mut TestAppContext) {
        let setup = Setup::new(cx);
        let window = setup.open(cx);
        assert!(setup.open(cx) == window);
        assert_eq!(cx.windows().len(), 1);
        assert_eq!(setup.launcher.homes().len(), 1);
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
}
