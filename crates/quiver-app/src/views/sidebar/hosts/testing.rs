use std::sync::Arc;
use std::time::Duration;

use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use quiver_state::connection::FakeBackend;

use crate::model::{AppModel, Route};
use crate::shell::AppShell;
use crate::views::remote::testing::{app_with_lab, arrived};
use crate::window::testing::rooted;

pub(super) use crate::views::remote::testing::LAB;

pub(super) const HEIGHT: f32 = 800.0;
const WIDTH: f32 = 1200.0;
const OPENING: Duration = Duration::from_millis(460);

pub(super) struct Opened<'a> {
    pub app: Entity<AppModel>,
    pub backend: Arc<FakeBackend>,
    pub cx: &'a mut VisualTestContext,
}

impl<'a> Opened<'a> {
    pub(super) fn new(cx: &'a mut TestAppContext) -> Self {
        let (app, backend) = app_with_lab(cx);
        let model = app.clone();
        let (_, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
        cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        Self { app, backend, cx }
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

    pub(super) fn is_open(&self) -> bool {
        self.app.read_with(self.cx, |app, _| app.overview.is_open())
    }

    pub(super) fn route(&self) -> Route {
        self.app.read_with(self.cx, |app, _| app.route().clone())
    }

    pub(super) async fn arrived(&self) {
        arrived(&self.app, self.cx).await;
        assert_eq!(self.switches(), 1);
    }

    pub(super) fn switches(&self) -> usize {
        self.backend.call_count("switch_connection lab")
    }
}
