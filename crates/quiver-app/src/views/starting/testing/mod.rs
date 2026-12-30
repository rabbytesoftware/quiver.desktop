mod modals_of;
mod no_release;
mod page_and_modals;
mod picks_last;

use std::sync::Arc;

use gpui::{Entity, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};
use quiver_state::arrow_details::invoke::{KeychainLimits, Starts, StartsDeps};
use quiver_state::core_api::{CoreApi, FakeCoreApi, Method};
use quiver_state::domain::{ArrowState, Extends, RuntimeUpdate};
use quiver_state::namespace::{bare_namespace, name_in};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::queries::Host;
use quiver_state::saved_settings::{in_memory_settings, SavedSettings};
use quiver_state::settings::ConfigQueues;
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};
use serde_json::{json, Value};
use tokio::runtime::Builder;

use self::no_release::NoRelease;
use crate::demo::testing::{demo_services_on, TestWaker};
use crate::model::AppModel;
use crate::views::showing::click;

pub use self::modals_of::ModalsOf;
pub use self::page_and_modals::PageAndModals;
pub use self::picks_last::PicksTheLast;

pub const GAME: &str = "github.com/acme/game@stable";
pub const START_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/execute";
pub const STOP_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/stop";
pub const UNINSTALL_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/uninstall";
pub const GAME_PATH: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
const GAME_MANIFEST: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable/manifest";
const EXTENSION_TYPE: &str = "maps";
const ACCEPTED: u16 = 202;

pub fn run_step(command: &str) -> Value {
    json!({
        "type": "run", "title": "Work", "command": command, "elevated": false, "timeout": ""
    })
}

pub fn targets_with(
    lifecycle: Value,
    methods: Value,
) -> Value {
    let requirements = json!({"cpu_cores": 1, "memory_gb": 1, "disk_gb": 1});
    let mut every =
        json!({"install": [], "update": [], "execute": [], "stop": [], "uninstall": []});
    let declared = lifecycle.as_object().unwrap().clone();
    every.as_object_mut().unwrap().extend(declared);
    json!({"linux/amd64": {
        "requirements": requirements, "lifecycle": every, "methods": methods
    }})
}

fn core_with_the_game() -> FakeCoreApi {
    let core = FakeCoreApi::with_examples().unwrap();
    let start = json!({"execute": [run_step("serve ${GAME_PORT}")]});
    core.route(
        Method::Get,
        GAME_MANIFEST,
        json!({
            "namespace": "github.com/acme/game", "name": "Game", "tags": null,
            "variables": [], "targets": targets_with(start, json!({})),
            "manifest": {"netbridge": [
                {"name": "GAME_PORT", "protocol": "udp", "default": 1, "required": true}
            ]}
        }),
    );
    for path in [START_GAME, STOP_GAME, UNINSTALL_GAME] {
        core.route_status(Method::Post, path, ACCEPTED, None);
    }
    core
}

pub async fn core_app(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    core_app_saving(in_memory_settings(), cx).await
}

pub async fn core_app_saving(
    saved: SavedSettings,
    cx: &mut TestAppContext,
) -> (Entity<AppModel>, FakeCoreApi) {
    core_app_on(Builder::new_multi_thread(), saved, cx).await
}

pub async fn core_app_on(
    builder: Builder,
    saved: SavedSettings,
    cx: &mut TestAppContext,
) -> (Entity<AppModel>, FakeCoreApi) {
    cx.executor().allow_parking();
    let mut services = demo_services_on(builder, cx).await;
    let core = core_with_the_game();
    let api: Arc<dyn CoreApi> = Arc::new(core.clone());
    let wired = Arc::get_mut(&mut services).unwrap();
    wired.saved = saved;
    wired.host = Host::new(api.clone());
    wired.starts = Starts::new(StartsDeps {
        api: api.clone(),
        host: wired.host.clone(),
        arrows: wired.arrows.clone(),
        downloads: wired.downloads.clone(),
        saved: wired.saved.clone(),
        queries: wired.queries.clone(),
        release: Arc::new(NoRelease),
        limits: KeychainLimits::default(),
    });
    wired.core_config = ConfigQueues::new(api.clone(), wired.handle().clone());
    wired.api = api;
    let app = cx.update(|cx| {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        quiver_ui::install(cx, mode, backing, &Tokens::neutral(mode, backing));
        AppModel::install(cx, services, true)
    });
    (app, core)
}

pub fn is_not_installed(core: &FakeCoreApi) {
    core.route(
        Method::Get,
        GAME_PATH,
        json!({
            "namespace": GAME, "name": "Game", "description": "", "tags": null,
            "state": "absent", "user_installed": true
        }),
    );
}

pub fn keep(
    model: &AppModel,
    rows: &[(&str, Option<&str>)],
) {
    let records: Vec<ArrowCatalogRecord> = rows
        .iter()
        .map(|(namespace, parent)| ArrowCatalogRecord {
            namespace: (*namespace).into(),
            name: name_in(namespace).into(),
            parent: parent.map(Into::into),
            extends: parent.map(|app| Extends {
                namespace: bare_namespace(app).into(),
                extension_type: EXTENSION_TYPE.into(),
            }),
            ..ArrowCatalogRecord::default()
        })
        .collect();
    let arrows = &model.services.arrows;
    arrows.set_catalog(&records);
    for (namespace, _) in rows {
        arrows.apply_runtime_update(RuntimeUpdate {
            namespace: (*namespace).into(),
            state: ArrowState::Ready,
            ..RuntimeUpdate::default()
        });
    }
}

pub fn press_key(
    window: &mut VisualTestContext,
    key: &str,
) {
    window.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).unwrap();
    window.simulate_event(KeyUpEvent { keystroke });
    window.run_until_parked();
}

pub fn press(
    window: &mut VisualTestContext,
    button: &'static str,
) {
    click(window, button);
}

pub async fn wait_for<T: 'static>(
    entity: &Entity<T>,
    cx: &mut TestAppContext,
    wanted: impl Fn(&T) -> bool,
) {
    let mut rests = cx.update(TestWaker::of).rests();
    loop {
        rests.borrow_and_update();
        cx.run_until_parked();
        if entity.read_with(cx, |state, _| wanted(state)) {
            return;
        }
        rests.changed().await.unwrap();
    }
}
