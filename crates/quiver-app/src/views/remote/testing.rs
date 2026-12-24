use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use quiver_state::connection::FakeBackend;
use quiver_state::domain::{local_connection, ConnectionConfig, ConnectionKind, ConnectionStatus};
use quiver_state::settings::RemoteControl;
use quiver_theme::Mode;

use crate::demo::testing::demo_services;
use crate::model::AppModel;
use crate::window::testing::wear;

pub(crate) const LAB: &str = "lab";

fn lab() -> ConnectionConfig {
    ConnectionConfig {
        id: LAB.into(),
        name: "Home Lab".into(),
        kind: ConnectionKind::Remote,
        url: Some("http://lab:7420".into()),
        api_version: "v0".into(),
    }
}

pub(crate) fn app_with_lab(cx: &mut TestAppContext) -> (Entity<AppModel>, Arc<FakeBackend>) {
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
    (app, backend)
}

pub(crate) async fn arrived(
    app: &Entity<AppModel>,
    cx: &TestAppContext,
) {
    let connections = app.read_with(cx, |app, _| app.services.connections.store().clone());
    let mut changes = connections.subscribe();
    while connections.read(|state| state.active_id != LAB) {
        changes.changed().await.unwrap();
    }
}
