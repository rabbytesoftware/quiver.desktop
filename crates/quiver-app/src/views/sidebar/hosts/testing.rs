use std::sync::Arc;
use std::time::Duration;

use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use quiver_state::connection::FakeBackend;
use quiver_state::domain::{local_connection, ConnectionConfig, ConnectionKind, ConnectionStatus};
use quiver_state::settings::RemoteControl;
use quiver_theme::Mode;

use crate::demo::testing::demo_services;
use crate::model::{AppModel, Route};
use crate::shell::AppShell;
use crate::window::testing::{rooted, wear};

pub(super) const LAB: &str = "lab";
pub(super) const HEIGHT: f32 = 800.0;
const WIDTH: f32 = 1200.0;
const OPENING: Duration = Duration::from_millis(460);

pub(super) struct Opened<'a> {
    pub app: Entity<AppModel>,
    pub backend: Arc<FakeBackend>,
    pub cx: &'a mut VisualTestContext,
}

fn lab() -> ConnectionConfig {
    ConnectionConfig {
        id: LAB.into(),
        name: "Home Lab".into(),
        kind: ConnectionKind::Remote,
        url: Some("http://lab:7420".into()),
        api_version: "v0".into(),
    }
}

impl<'a> Opened<'a> {
    pub(super) fn new(cx: &'a mut TestAppContext) -> Self {
        cx.executor().allow_parking();
        let runtime = Box::leak(Box::new(tokio::runtime::Runtime::new().unwrap()));
        let mut services = demo_services(runtime, cx);
        let backend = Arc::new(FakeBackend::new());
        Arc::get_mut(&mut services).unwrap().backend = backend.clone();
        let hosts = vec![local_connection(), lab()];
        services.connections.set_from_event(hosts, "local");
        services.status.set_status(ConnectionStatus::Ready);
        services.library.enter("local");
        let app = cx.update(|cx| {
            wear(cx, Mode::Light);
            AppModel::install(cx, services, true)
        });
        app.update(cx, |app, _| app.remote_control = RemoteControl::On);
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
        let connections = self
            .app
            .read_with(self.cx, |app, _| app.services.connections.store().clone());
        let mut changes = connections.subscribe();
        while connections.read(|state| state.active_id != LAB) {
            changes.changed().await.unwrap();
        }
        assert_eq!(self.switches(), 1);
    }

    pub(super) fn switches(&self) -> usize {
        self.backend.call_count("switch_connection lab")
    }
}
