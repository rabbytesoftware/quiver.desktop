use std::sync::Arc;
use std::time::Duration;

use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use quiver_state::connection::FakeBackend;

use crate::model::{AppModel, Route};
use crate::shell::AppShell;
use crate::views::remote::testing::{app_with_lab, arrived};
use crate::views::sidebar::Sidebar;
use crate::window::testing::rooted;

pub(super) use crate::views::remote::testing::LAB;

pub(super) const HERE: &str = "local";
pub(super) const OF_LAB: &str = "lab-things";
pub(super) const OF_HERE: &str = "here-things";
pub(super) const HEIGHT: f32 = 800.0;
const WIDTH: f32 = 1200.0;
pub(super) const OPENING: Duration = Duration::from_millis(460);

pub(super) struct Opened<'a> {
    pub app: Entity<AppModel>,
    pub backend: Arc<FakeBackend>,
    pub sidebar: Entity<Sidebar>,
    pub cx: &'a mut VisualTestContext,
}

impl<'a> Opened<'a> {
    pub(super) async fn new(cx: &'a mut TestAppContext) -> Self {
        let (app, backend) = app_with_lab(cx).await;
        app.read_with(cx, |app, _| {
            let library = &app.services.library;
            for (host, folder) in [(LAB, OF_LAB), (HERE, OF_HERE)] {
                library.enter(host);
                library.edit(|tree| tree.add_folder(folder, folder));
            }
        });
        let model = app.clone();
        let (shell, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        let sidebar = shell.read_with(cx, |shell, _| shell.sidebar());
        Self {
            app,
            backend,
            sidebar,
            cx,
        }
    }

    pub(super) fn after(
        &mut self,
        span: Duration,
    ) {
        self.cx.executor().advance_clock(span);
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    pub(super) fn open_overview(&mut self) {
        crate::views::starting::testing::press(self.cx, "sidebar.hosts");
        self.settled();
        assert!(self.is_open());
    }

    pub(super) fn settled(&mut self) {
        self.after(OPENING);
        self.after(OPENING);
    }

    pub(super) fn left(
        &mut self,
        selector: &'static str,
    ) -> f32 {
        let bounds = self.cx.debug_bounds(selector).expect(selector);
        f32::from(bounds.left())
    }

    pub(super) fn has_drawn(
        &mut self,
        selector: &'static str,
    ) -> bool {
        self.cx.debug_bounds(selector).is_some()
    }

    pub(super) fn shown_host(&self) -> String {
        self.app.read_with(self.cx, |app, _| {
            app.crossing.read(|crossing| crossing.shown().to_owned())
        })
    }

    pub(super) fn folders_of(
        &self,
        host: &str,
    ) -> Vec<String> {
        self.app.read_with(self.cx, |app, _| {
            let tree = app.services.library.saved_tree(host);
            tree.folders().map(|folder| folder.name.clone()).collect()
        })
    }

    pub(super) fn is_open(&self) -> bool {
        self.app.read_with(self.cx, |app, _| app.overview.is_open())
    }

    pub(super) fn route(&self) -> Route {
        self.app.read_with(self.cx, |app, _| app.route().clone())
    }

    pub(super) fn asks_for_a_host(&self) -> bool {
        self.app
            .read_with(self.cx, |app, _| app.modals.is_open("remote.adding"))
    }

    pub(super) async fn arrived(&self) {
        arrived(&self.app, self.cx).await;
        assert_eq!(self.switches(), 1);
    }

    pub(super) fn switches(&self) -> usize {
        self.backend.call_count("switch_connection lab")
    }
}
