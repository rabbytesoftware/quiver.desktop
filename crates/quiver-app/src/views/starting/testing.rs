use std::sync::Arc;

use async_trait::async_trait;
use gpui::{Entity, TestAppContext};
use quiver_state::arrow_details::invoke::{OwnRelease, Starts};
use quiver_state::arrow_details::release_variables::ReleaseFailure;
use quiver_state::core_api::{CoreApi, FakeCoreApi, Method};
use quiver_state::saved_settings::in_memory_settings;
use quiver_theme::Mode;
use serde_json::json;
use tokio::sync::mpsc;

use crate::model::AppModel;

pub const GAME: &str = "github.com/acme/game@stable";
pub const START_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/execute";
pub const STOP_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/stop";
const GAME_MANIFEST: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable/manifest";
const ACCEPTED: u16 = 202;

struct NoRelease;

#[async_trait]
impl OwnRelease for NoRelease {
    async fn variables(
        &self,
        _: Option<&str>,
    ) -> Result<Vec<(String, String)>, ReleaseFailure> {
        Ok(Vec::new())
    }
}

fn core_with_the_game() -> FakeCoreApi {
    let core = FakeCoreApi::with_examples().unwrap();
    core.route(
        Method::Get,
        GAME_MANIFEST,
        json!({
            "namespace": "github.com/acme/game", "name": "Game", "tags": null,
            "variables": [], "targets": {},
            "manifest": {"netbridge": [
                {"name": "GAME_PORT", "protocol": "udp", "default": 1, "required": true}
            ]}
        }),
    );
    for path in [START_GAME, STOP_GAME] {
        core.route_status(Method::Post, path, ACCEPTED, None);
    }
    core
}

pub fn core_app(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    cx.executor().allow_parking();
    let runtime = Box::leak(Box::new(tokio::runtime::Runtime::new().unwrap()));
    let mut services = crate::demo::services(runtime).unwrap();
    let core = core_with_the_game();
    let api: Arc<dyn CoreApi> = Arc::new(core.clone());
    let wired = Arc::get_mut(&mut services).unwrap();
    wired.starts = Starts::new(
        api.clone(),
        wired.host.clone(),
        wired.arrows.clone(),
        in_memory_settings(),
        wired.queries.clone(),
        Arc::new(NoRelease),
    );
    wired.api = api;
    let app = cx.update(|cx| {
        quiver_ui::install(cx, Mode::Light);
        AppModel::install(cx, services, true)
    });
    (app, core)
}

pub async fn wait_model(
    app: &Entity<AppModel>,
    cx: &mut TestAppContext,
    wanted: impl Fn(&AppModel) -> bool,
) {
    let (tell, mut changes) = mpsc::unbounded_channel();
    let _watching = cx.update(|cx| {
        cx.observe(app, move |_, _| {
            tell.send(()).ok();
        })
    });
    while !app.read_with(cx, |model, _| wanted(model)) {
        changes.recv().await.unwrap();
    }
}
