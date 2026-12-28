mod followed;
mod page_and_modals;
mod page_rig;

use gpui::prelude::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ConnectionConfig, ConnectionKind, ConnectionStatus};
use quiver_state::namespace::{bare_namespace, name_in, namespace_segment};
use quiver_state::saved_settings::{in_memory_settings, SavedSettings};
use serde_json::{json, Value};

use crate::model::AppModel;
use crate::views::arrow_page::settings_dialog::SettingsDialog;
use crate::views::arrow_page::shown_arrow::ShownArrow;
use crate::views::refused::tell_refusals_here;
use crate::views::starting::testing::{core_app_saving, keep, wait_for, ModalsOf, GAME};

pub use followed::follow;
pub use page_rig::{page_for_windows, page_of, page_shown, PageRig};

const PLATFORM_PATH: &str = "/v0/system/platform";
const PLATFORM: &str = "linux/amd64";
const NIGHTLY: &str = "github.com/acme/game@nightly";
const TOOL: &str = "github.com/acme/unpacker@stable";

pub struct Rig<'a> {
    pub app: Entity<AppModel>,
    pub core: FakeCoreApi,
    pub arrow: Entity<ShownArrow>,
    pub settings: Option<Entity<SettingsDialog>>,
    pub window: &'a mut VisualTestContext,
}

pub fn path_of(namespace: &str) -> String {
    format!("/v0/arrow/{}", namespace_segment(namespace))
}

fn with(
    mut base: Value,
    extra: Value,
) -> Value {
    let extra = extra.as_object().unwrap().clone();
    base.as_object_mut().unwrap().extend(extra);
    base
}

fn detail(
    namespace: &str,
    extra: Value,
) -> Value {
    let base = json!({
        "namespace": namespace, "name": name_in(namespace), "description": "A game.",
        "state": "ready", "user_installed": true, "selector_kind": "channel",
        "resolved_ref": "v2", "installed_commit": "0123456789abcdef",
        "installed_at": "2026-12-17T10:00:00Z"
    });
    with(base, extra)
}

fn target(command: &str) -> Value {
    let run = |title: &str, command: &str| {
        json!([{
            "type": "run", "title": title, "command": command, "elevated": false, "timeout": ""
        }])
    };
    json!({
        "requirements": {"cpu_cores": 1, "memory_gb": 1, "disk_gb": 1},
        "lifecycle": {
            "install": run("Unpack", "tar"), "update": run("Unpack", "tar"),
            "execute": run("Serve", &format!("{command} ${{NAME}}")), "stop": [], "uninstall": []
        },
        "methods": {}
    })
}

fn manifest(namespace: &str) -> Value {
    let variable = |name: &str, extra: Value| with(json!({"name": name, "description": ""}), extra);
    json!({
        "namespace": bare_namespace(namespace), "name": name_in(namespace), "tags": null,
        "variables": [
            variable("NAME", json!({"type": "string"})),
            variable("SLOTS", json!({"type": "number", "max": 10})),
            variable("OPEN", json!({"type": "boolean"})),
            variable("MODE", json!({
                "type": "select", "values": ["easy", "hard"], "default": "easy"
            })),
            variable("TOKEN", json!({"type": "string", "sensitive": true})),
        ],
        "targets": {"linux/amd64": target("serve"), "windows/amd64": target("serve.exe")},
        "manifest": {"name": name_in(namespace), "description": "A game."}
    })
}

pub fn declare(
    core: &FakeCoreApi,
    namespace: &str,
    extra: Value,
) {
    let path = format!("{}/manifest", path_of(namespace));
    core.route(Method::Get, &path, with(manifest(namespace), extra));
}

pub fn only_for_windows(
    core: &FakeCoreApi,
    namespace: &str,
) {
    let targets = json!({"windows/amd64": target("serve.exe")});
    declare(core, namespace, json!({"targets": targets}));
}

pub fn serve(
    core: &FakeCoreApi,
    namespace: &str,
    extra: Value,
) {
    let (path, bare) = (path_of(namespace), path_of(bare_namespace(namespace)));
    let tool = json!({"namespace": TOOL, "type": "tool"});
    let channels = json!([
        {"name": "stable", "kind": "ordered", "latest": "v2", "count": 2, "members": ["v2", "v1"]},
        {"name": "nightly", "kind": "pointer", "latest": "nightly"}
    ]);
    for (path, answer) in [
        (path.clone(), detail(namespace, extra)),
        (format!("{path}/manifest"), manifest(namespace)),
        (
            format!("{path}/dependencies"),
            json!({"dependencies": [tool]}),
        ),
        (format!("{path}/dependents"), json!({"dependents": []})),
        (
            format!("{path}/usage"),
            json!({"bytes": 1_500_000, "files": 12, "measured_at": ""}),
        ),
        (format!("{bare}/channels"), json!({"channels": channels})),
    ] {
        core.route(Method::Get, &path, answer);
    }
}

pub async fn app_with(
    saved: SavedSettings,
    rows: &[(&str, Option<&str>)],
    extra: Value,
    cx: &mut TestAppContext,
) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app_saving(saved, cx).await;
    serve(&core, NIGHTLY, extra.clone());
    serve(&core, GAME, extra);
    core.route_status(Method::Post, &path_of(NIGHTLY), 201, None);
    core.route(Method::Get, PLATFORM_PATH, json!({"platform": PLATFORM}));
    app.update(cx, |model, _| {
        model.demo = false;
        keep(model, rows);
        model.services.status.set_status(ConnectionStatus::Ready);
    });
    let host = app.read_with(cx, |model, _| model.services.host.clone());
    let here = ConnectionConfig {
        id: host.id(),
        name: String::new(),
        kind: ConnectionKind::Local,
        url: None,
        api_version: String::new(),
    };
    host.read_platform(&here, PLATFORM).await;
    (app, core)
}

async fn is_read(
    arrow: &Entity<ShownArrow>,
    cx: &mut TestAppContext,
) {
    wait_for(arrow, cx, |arrow| {
        assert_eq!(arrow.failure(), None);
        let whole = arrow.detail().filter(|detail| !detail.channels.is_empty());
        whole.is_some_and(|detail| !detail.dependencies.is_empty())
    })
    .await;
}

pub async fn shown<'a>(
    rows: &[(&str, Option<&str>)],
    extra: Value,
    cx: &'a mut TestAppContext,
) -> Rig<'a> {
    shown_saving(in_memory_settings(), rows, extra, cx).await
}

pub async fn shown_saving<'a>(
    saved: SavedSettings,
    rows: &[(&str, Option<&str>)],
    extra: Value,
    cx: &'a mut TestAppContext,
) -> Rig<'a> {
    let (app, core) = app_with(saved, rows, extra, cx).await;
    rig_of(app, core, GAME, cx).await
}

pub async fn shown_by_name<'a>(
    asked: &str,
    rows: &[(&str, Option<&str>)],
    cx: &'a mut TestAppContext,
) -> Rig<'a> {
    let (app, core) = app_with(in_memory_settings(), rows, json!({}), cx).await;
    rig_of(app, core, asked, cx).await
}

pub async fn shown_pinned<'a>(
    pinned: &str,
    extra: Value,
    cx: &'a mut TestAppContext,
) -> Rig<'a> {
    let rows = [(pinned, None)];
    let (app, core) = app_with(in_memory_settings(), &rows, json!({}), cx).await;
    serve(&core, pinned, extra);
    rig_of(app, core, pinned, cx).await
}

async fn rig_of<'a>(
    app: Entity<AppModel>,
    core: FakeCoreApi,
    asked: &str,
    cx: &'a mut TestAppContext,
) -> Rig<'a> {
    let shown = app.clone();
    let arrow = cx.new(|cx| ShownArrow::new(shown, asked.into(), cx));
    is_read(&arrow, cx).await;
    let modals = app.clone();
    let (_, window) = cx.add_window_view(move |window, cx| {
        tell_refusals_here(&modals, window, cx);
        let shown = cx.new(|_| ModalsOf(modals));
        Root::new(shown, window, cx)
    });
    Rig {
        app,
        core,
        arrow,
        settings: None,
        window,
    }
}
