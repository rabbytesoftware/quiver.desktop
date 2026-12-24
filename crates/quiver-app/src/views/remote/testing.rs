use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use quiver_state::connection::FakeBackend;
use quiver_state::domain::{local_connection, ConnectionConfig, ConnectionKind, ConnectionStatus};
use quiver_state::settings::RemoteControl;
use quiver_state::sidebar::HostCrossing;
use quiver_theme::Mode;

use crate::demo::testing::{demo_services, TestWaker};
use crate::model::AppModel;
use crate::window::testing::wear;

pub(crate) const LAB: &str = "lab";
pub(crate) const NAS: &str = "nas";

fn remote(
    id: &str,
    name: &str,
) -> ConnectionConfig {
    ConnectionConfig {
        id: id.into(),
        name: name.into(),
        kind: ConnectionKind::Remote,
        url: Some(format!("http://{id}:7420")),
        api_version: "v0".into(),
    }
}

pub(crate) fn app_with_lab(cx: &mut TestAppContext) -> (Entity<AppModel>, Arc<FakeBackend>) {
    cx.executor().allow_parking();
    let mut services = demo_services(cx);
    let backend = Arc::new(FakeBackend::new());
    Arc::get_mut(&mut services).unwrap().backend = backend.clone();
    let hosts = vec![
        local_connection(),
        remote(LAB, "Home Lab"),
        remote(NAS, "Nas"),
    ];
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

pub(crate) async fn until(
    app: &Entity<AppModel>,
    cx: &TestAppContext,
    is_so: impl Fn(&HostCrossing) -> bool,
) {
    cx.read_global(|waker: &TestWaker, _| waker.clone())
        .learn()
        .await;
    let crossing = app.read_with(cx, |app, _| app.crossing.clone());
    let mut changes = crossing.subscribe();
    while !crossing.read(&is_so) {
        changes.changed().await.unwrap();
    }
}

pub(crate) async fn arrived(
    app: &Entity<AppModel>,
    cx: &TestAppContext,
) {
    let is_there = |crossing: &HostCrossing| crossing.shown() == LAB && !crossing.is_under_way();
    until(app, cx, is_there).await;
}
