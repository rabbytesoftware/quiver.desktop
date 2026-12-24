use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use gpui::{AnyWindowHandle, AppContext as _, Empty, TestAppContext, VisualTestContext};
use quiver_arrow_host::{
    ArrowHosts, ArrowRequest, ArrowResponse, ArrowUpstream, HostToWindow, WindowToHost, WsRelay,
};
use quiver_state::persistence::InMemoryKeyValueStore;
use quiver_theme::Mode;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use super::{OwnWindows, OwnWindowsDeps};
use crate::menu::{CloseWindow, ReloadPage};
use crate::services::arrow_windows::{
    ArrowWindows, HelperArgs, HelperLauncher, HelperLink, PageHome, ParentHandle,
};
use crate::services::Result;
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
    ) -> Result<HelperLink> {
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
    _runtime: tokio::runtime::Runtime,
}

impl Setup {
    fn new(cx: &mut TestAppContext) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread().build().unwrap();
        let launcher = Arc::new(FakeLauncher::default());
        let seen = Rc::new(RefCell::new(Vec::new()));
        let (waited, stopped) = (seen.clone(), seen.clone());
        let deps = OwnWindowsDeps {
            windows: ArrowWindows::new(
                launcher.clone(),
                Arc::new(ArrowHosts::new()),
                Arc::new(NoUpstream),
            ),
            pages: None,
            store: Arc::new(InMemoryKeyValueStore::default()),
            backing: Backing::Opaque,
            expect_window: Rc::new(|| Box::new(|window| Some(ParentHandle::nowhere(window)))),
            wait_for_page_to_go: Rc::new(move || waited.borrow_mut().push("page gone".to_owned())),
            stop_arrow: Rc::new(move |arrow| stopped.borrow_mut().push(format!("stop {arrow}"))),
        };
        cx.update(|cx| {
            quiver_ui::install(cx, Mode::Light);
            crate::menu::install(cx);
            OwnWindows::install(deps, cx);
        });
        Self {
            launcher,
            seen,
            _runtime: runtime,
        }
    }

    fn open(
        &self,
        cx: &mut TestAppContext,
    ) -> AnyWindowHandle {
        let _in_runtime = self._runtime.enter();
        cx.update(|cx| OwnWindows::open(cx, (DOOM, NAME), |_, cx| cx.new(|_| Empty).into()))
            .unwrap();
        cx.windows()[0]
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
fn quiver_closing_the_windows_itself_stops_no_arrow(cx: &mut TestAppContext) {
    let setup = Setup::new(cx);
    setup.open(cx);
    cx.update(OwnWindows::close_all);
    assert_eq!(setup.seen.take(), ["page gone"]);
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
