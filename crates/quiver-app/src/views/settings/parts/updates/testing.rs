use gpui::{AppContext, Entity, TestAppContext};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ArrowState, RuntimeUpdate, QUIVER_CORE_NAMESPACE};
use quiver_state::namespace::encode_uri_component;
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::settings::SettingsTab;
use serde_json::json;

use crate::model::{AppModel, Route};
use crate::views::settings::SettingsView;
use crate::views::starting::testing::core_app;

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

pub async fn with_two_versions(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app(cx).await;
    let encoded = encode_uri_component(&stable());
    core.route(
        Method::Get,
        &format!("/v0/arrow/{encoded}"),
        json!({"namespace": stable(), "name": "Quiver Core", "state": "ready", "user_installed": true}),
    );
    core.route(
        Method::Get,
        &format!("/v0/arrow/{encoded}/manifest"),
        json!({"namespace": QUIVER_CORE_NAMESPACE, "name": "Quiver Core", "targets": {}}),
    );
    app.update(cx, |model, _| {
        let arrows = &model.services.arrows;
        let versions = [(nightly(), LONG_AGO), (stable(), TODAY)];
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
    (app, core)
}

pub fn settings(
    app: Entity<AppModel>,
    cx: &mut TestAppContext,
) -> Entity<SettingsView> {
    let tab = SettingsTab::Engine;
    app.update(cx, |app, cx| app.navigate(Route::Settings { tab }, cx));
    cx.new(|cx| SettingsView::new(app, cx))
}
