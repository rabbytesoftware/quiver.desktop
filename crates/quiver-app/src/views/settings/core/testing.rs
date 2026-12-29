use gpui::{AppContext, Entity, TestAppContext};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ArrowState, RuntimeUpdate, QUIVER_CORE_NAMESPACE};
use quiver_state::listeners::Listeners;
use quiver_state::namespace::{bare_namespace, encode_uri_component, namespace_segment};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::settings::QuiverPart;
use serde_json::{json, Value};

use super::CoreSettings;
use crate::model::AppModel;
use crate::views::arrow_page::testing::follow;
use crate::views::starting::testing::{core_app, run_step, targets_with, wait_for};

pub const LONG_AGO: &str = "2026-11-01T10:00:00Z";
pub const TODAY: &str = "2026-12-24T10:00:00Z";

pub fn failure(message: &str) -> ActionFailure {
    ActionFailure {
        status: None,
        message: message.into(),
    }
}

pub fn nightly() -> String {
    format!("{QUIVER_CORE_NAMESPACE}@nightly")
}

pub fn stable() -> String {
    format!("{QUIVER_CORE_NAMESPACE}@stable")
}

pub fn update_of(namespace: &str) -> String {
    format!("/v0/runtime/{}/update", encode_uri_component(namespace))
}

pub fn check_of(part: QuiverPart) -> String {
    format!("/v0/arrow/{}", namespace_segment(part.namespace()))
}

fn detail_of(namespace: &str) -> Value {
    json!({
        "namespace": namespace, "name": "Quiver", "state": "ready", "user_installed": true,
        "resolved_ref": "v1", "available": {"ref": "v99", "commit": "c"},
    })
}

pub fn want_consent(
    core: &FakeCoreApi,
    namespace: &str,
) {
    let update = json!({"update": [run_step("move ${PORT}")]});
    let manifest = json!({
        "namespace": namespace, "name": "Quiver", "tags": null, "variables": [],
        "targets": targets_with(update, json!({})),
        "manifest": {"netbridge": [
            {"name": "PORT", "protocol": "tcp", "default": 1, "required": true}
        ]}
    });
    let path = format!("{}/manifest", detail_path(namespace));
    core.route(Method::Get, &path, manifest);
}

pub fn detail_path(namespace: &str) -> String {
    format!("/v0/arrow/{}", encode_uri_component(namespace))
}

pub fn install_a_build(
    core: &FakeCoreApi,
    namespace: &str,
    commit: &str,
) {
    let mut detail = detail_of(namespace);
    detail["installed_commit"] = json!(commit);
    core.route(Method::Get, &detail_path(namespace), detail);
}

pub fn fail_a_step(
    core: &FakeCoreApi,
    namespace: &str,
    job: &str,
    error: &str,
) {
    let mut detail = detail_of(namespace);
    detail["last_return"] = json!({
        "job_id": job, "method": "_update", "outcome": "failed",
        "steps": [{"index": 0, "title": "Swapping", "type": "run", "status": "failed", "error": error}],
    });
    core.route(Method::Get, &detail_path(namespace), detail);
}

pub fn know(
    core: &FakeCoreApi,
    namespace: &str,
) {
    let path = detail_path(namespace);
    core.route(Method::Get, &path, detail_of(namespace));
    core.route(
        Method::Get,
        &format!("{path}/manifest"),
        json!({"namespace": namespace, "name": "Quiver", "targets": {}}),
    );
}

pub async fn with_two_versions(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app(cx).await;
    for part in [stable(), QuiverPart::Desktop.namespace().to_owned()] {
        know(&core, &part);
    }
    list_two_versions(&app, cx);
    (app, core)
}

pub async fn with_two_versions_followed(
    cx: &mut TestAppContext
) -> (Entity<AppModel>, FakeCoreApi, Listeners) {
    let (app, core) = with_two_versions(cx).await;
    let listed = [QUIVER_CORE_NAMESPACE, QuiverPart::Desktop.namespace()].map(|namespace| {
        json!({
            "namespace": bare_namespace(namespace), "name": "Quiver",
            "versions": [{"ref": "stable", "resolved_ref": "v1", "state": "ready"}],
        })
    });
    core.route(Method::Get, "/v0/arrow?user_installed=true", json!(listed));
    let listeners = follow(&app, &core, cx).await;
    wait_for(&app, cx, |model| {
        let services = &model.services;
        let queue = services.downloads.of(&services.host.id()).queue;
        let is_listed = services.arrows.live_state(&stable()) == Some(ArrowState::Ready);
        is_listed && !queue.jobs.is_empty()
    })
    .await;
    (app, core, listeners)
}

pub fn list_two_versions(
    app: &Entity<AppModel>,
    cx: &mut TestAppContext,
) {
    app.update(cx, |model, _| {
        let arrows = &model.services.arrows;
        let desktop = QuiverPart::Desktop.namespace().to_owned();
        let versions = [(nightly(), LONG_AGO), (stable(), TODAY), (desktop, TODAY)];
        arrows.show_rows(
            &versions
                .clone()
                .map(|(namespace, used)| ArrowCatalogRecord {
                    namespace,
                    last_used_at: Some(used.into()),
                    ..ArrowCatalogRecord::default()
                }),
        );
        for (namespace, _) in versions {
            arrows.seed_initial_state(RuntimeUpdate {
                namespace,
                state: ArrowState::Ready,
                ..RuntimeUpdate::default()
            });
        }
    });
}

pub fn core_settings(
    app: Entity<AppModel>,
    cx: &mut TestAppContext,
) -> Entity<CoreSettings> {
    cx.new(|cx| CoreSettings::new(app, cx))
}
