use std::sync::Arc;

use async_trait::async_trait;
use gpui::{Entity, TestAppContext};
use quiver_state::connection::FakeBackend;
use quiver_state::core_api::FakeCoreApi;
use quiver_state::domain::LOCAL_CONNECTION_ID;
use quiver_state::listeners::{
    setup_listeners, AnnouncedRows, ListenerDeps, Listeners, SelfAnnounceHook,
};
use quiver_state::transport::ws_manager::WsManager;

use crate::model::AppModel;

struct Nobody;

#[async_trait]
impl SelfAnnounceHook for Nobody {
    async fn announce_self(&self) {}
}

pub async fn follow(
    app: &Entity<AppModel>,
    core: &FakeCoreApi,
    cx: &mut TestAppContext,
) -> Listeners {
    let api = Arc::new(core.clone());
    let (listening, handle) = app.read_with(cx, |model, _| {
        let services = &model.services;
        let deps = ListenerDeps {
            api: api.clone(),
            ws: WsManager::new(api),
            backend: Arc::new(FakeBackend::new()),
            cache: services.cache.clone(),
            key_value: services.key_value.clone(),
            arrows: services.arrows.clone(),
            library: services.library.clone(),
            status: services.status.clone(),
            host: services.host.clone(),
            downloads: services.downloads.clone(),
            saved: services.saved.clone(),
            queries: Some(services.queries.clone()),
            announce: Arc::new(Nobody),
            announced_rows: Arc::new(AnnouncedRows::open(
                services.key_value.clone(),
                LOCAL_CONNECTION_ID,
            )),
            now: Arc::new(|| 0),
        };
        (setup_listeners(deps), model.handle().clone())
    });
    handle.spawn(listening).await.unwrap()
}
