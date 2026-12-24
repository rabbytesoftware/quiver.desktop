use std::sync::Arc;

use gpui::{AnyWindowHandle, App, Entity};
use quiver_state::domain::connection::ConnectionStatus;
use quiver_state::observable::Store;
use serde_json::{json, Map, Value};
use tokio::runtime::Handle;

use super::{signal, start, state_changed};
use crate::model::AppModel;
use crate::services::AppServices;

pub fn attach(
    cx: &mut App,
    window: AnyWindowHandle,
    model: &Entity<AppModel>,
) {
    super::logs::install_logger();
    let services = model.read(cx).services.clone();
    let runtime = model.read(cx).handle().clone();
    let shown = services.clone();
    start(
        cx,
        window,
        runtime.clone(),
        Arc::new(move || state_of(&shown)),
    );
    tell_changes(services.arrows.store(), &runtime);
    tell_changes(services.status.store(), &runtime);
    tell_changes(services.connections.store(), &runtime);
    runtime.spawn(tell_when_ready(services));
}

fn state_of(services: &AppServices) -> Value {
    let connections = services.connections.snapshot();
    let entries = services.arrows.entries();
    let states: Map<String, Value> = entries
        .iter()
        .map(|arrow| {
            let state = format!("{:?}", arrow.state).to_lowercase();
            (arrow.namespace.clone(), json!(state))
        })
        .collect();
    let arrows: Vec<&String> = states.keys().collect();
    let surfaces: Map<String, Value> = entries
        .iter()
        .filter_map(|arrow| {
            let surface = arrow.active_run.as_ref()?.surface.as_ref()?;
            let ready = json!({ "ready": surface.ready });
            Some((arrow.namespace.clone(), ready))
        })
        .collect();
    let ids: Vec<&String> = connections.connections.iter().map(|c| &c.id).collect();
    json!({
        "arrows": arrows,
        "arrowStates": states,
        "surfaces": surfaces,
        "status": format!("{:?}", services.status.status()).to_lowercase(),
        "activeConnection": connections.active_id,
        "connections": ids,
        "arrowWindows": services.arrow_windows.snapshot(),
        "nativeMenu": crate::services::native_menu::record(),
    })
}

fn tell_changes<T: 'static>(
    store: &Store<T>,
    runtime: &Handle,
) {
    let mut changes = store.subscribe();
    runtime.spawn(async move {
        while changes.changed().await.is_ok() {
            state_changed();
        }
    });
}

async fn tell_when_ready(services: Arc<AppServices>) {
    let mut statuses = services.status.store().subscribe();
    let mut connections = services.connections.store().subscribe();
    loop {
        if services.status.status() == ConnectionStatus::Ready {
            let active = services.connections.snapshot().active_id;
            signal("core.ready");
            signal(&format!("connection.ready:{active}"));
        }
        let changed = tokio::select! {
            changed = statuses.changed() => changed,
            changed = connections.changed() => changed,
        };
        if changed.is_err() {
            return;
        }
    }
}
