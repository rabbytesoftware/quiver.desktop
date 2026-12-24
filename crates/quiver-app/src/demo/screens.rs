use quiver_state::console::CoreVersions;
use quiver_state::domain::{
    local_connection, ActiveRun, ArrowState, ArrowSurface, ConnectionConfig, ConnectionKind,
    ConnectionStatus, RuntimeUpdate, SurfaceMode,
};

use crate::model::AppModel;

pub const RUNNING_APP: &str = "github.com/rabbyte/grafana";

fn remote(
    id: &str,
    name: &str,
    url: &str,
) -> ConnectionConfig {
    ConnectionConfig {
        id: id.into(),
        name: name.into(),
        kind: ConnectionKind::Remote,
        url: Some(url.into()),
        api_version: "v0".into(),
    }
}

pub fn seed(model: &AppModel) {
    let mut local = local_connection();
    local.name = "Mock · Normal".into();
    model.services.connections.set_from_event(
        vec![
            local,
            remote(
                "mock-home-lab",
                "Mock · Home Lab",
                "http://mock.home-lab.local:7420",
            ),
        ],
        "local",
    );
    model.services.status.set_status(ConnectionStatus::Ready);
    model.core_versions.set(Some(CoreVersions {
        version: "nightly".into(),
        channel: "nightly".into(),
        built_at: "2026-10-11T09:30:00Z".into(),
        ..CoreVersions::default()
    }));
    model.services.arrows.apply_runtime_update(RuntimeUpdate {
        namespace: RUNNING_APP.into(),
        state: ArrowState::Running,
        active_run: Some(ActiveRun {
            method: "execute".into(),
            pid: Some(4242),
            variables: Default::default(),
            steps: vec![],
            surface: Some(ArrowSurface {
                mode: SurfaceMode::Listen,
                path: "/".into(),
                ready: true,
            }),
        }),
        last_return: None,
        ..RuntimeUpdate::default()
    });
}
