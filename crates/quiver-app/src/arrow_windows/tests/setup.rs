use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use gpui::TestAppContext;
use quiver_arrow_host::WindowToHost;
use quiver_state::persistence::InMemoryKeyValueStore;
use quiver_theme::gradient::Backing;
use quiver_theme::Mode;
use tokio::sync::mpsc::UnboundedReceiver;

use super::super::testing::{fake_windows, FakeLauncher};
use super::super::*;
use super::one_button::OneButton;
use super::{notice, DOOM, NAME};
use crate::services::ParentHandle;
use crate::window::testing::wear;

pub(super) struct Setup {
    pub launcher: Arc<FakeLauncher>,
    pub seen: Rc<RefCell<Vec<String>>>,
    pub page_stays: Rc<Cell<bool>>,
    pub has_button: Rc<Cell<bool>>,
    runtime: tokio::runtime::Runtime,
    events: UnboundedReceiver<WindowEvent>,
}

impl Setup {
    pub fn new(cx: &mut TestAppContext) -> Self {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let (windows, launcher) = fake_windows();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let page_stays = Rc::new(Cell::new(false));
        let stays = page_stays.clone();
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
                stays
                    .get()
                    .then(|| -> PagesGone { Box::pin(std::future::pending()) })
            }),
            not_saved: Rc::new(move |name, _| told.borrow_mut().push(format!("not saved {name}"))),
            not_saved_line: Rc::new(|file, _| file.to_owned()),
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
            page_stays,
            has_button: Rc::new(Cell::new(true)),
            runtime,
        }
    }

    pub fn open(
        &self,
        cx: &mut TestAppContext,
    ) -> AnyWindowHandle {
        let _in_runtime = self.runtime.enter();
        let (failed, has_button) = (self.seen.clone(), self.has_button.clone());
        cx.update(|cx| {
            let header = |_: &mut Window, cx: &mut App| cx.new(|_| OneButton(has_button)).into();
            OwnWindows::open(cx, "local", DOOM, NAME, header, move |_| {
                failed.borrow_mut().push("failed".to_owned());
            });
        });
        cx.windows()[0]
    }

    pub fn page_says(
        &mut self,
        message: WindowToHost,
        cx: &mut TestAppContext,
    ) {
        self.launcher.page_says(message);
        self.runtime.block_on(self.events.recv());
        cx.run_until_parked();
    }

    pub fn page_did_not_save(
        &mut self,
        name: &str,
        cx: &mut TestAppContext,
    ) {
        let name = name.to_owned();
        self.page_says(WindowToHost::NotSaved { name }, cx);
    }
}
