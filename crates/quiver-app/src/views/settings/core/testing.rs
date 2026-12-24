mod never_answers;
mod sent_patches;
mod takes_patches;

use std::sync::Arc;

use gpui::{App, AppContext, Entity, TestAppContext};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ArrowState, RuntimeUpdate, QUIVER_CORE_NAMESPACE};
use quiver_state::namespace::{encode_uri_component, namespace_segment};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::settings::{ConfigPatches, QuiverPart};
use quiver_state::transport::api::RawFetch;
use serde_json::json;

use super::CoreSettings;
use crate::model::AppModel;
use crate::views::starting::testing::core_app;

pub use never_answers::NeverAnswers;
pub use sent_patches::SentPatches;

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

fn know(
    core: &FakeCoreApi,
    namespace: &str,
) {
    let encoded = encode_uri_component(namespace);
    core.route(
        Method::Get,
        &format!("/v0/arrow/{encoded}"),
        json!({
            "namespace": namespace, "name": "Quiver", "state": "ready", "user_installed": true,
            "resolved_ref": "v1", "available": {"ref": "v99", "commit": "c"},
        }),
    );
    core.route(
        Method::Get,
        &format!("/v0/arrow/{encoded}/manifest"),
        json!({"namespace": namespace, "name": "Quiver", "targets": {}}),
    );
}

pub fn with_two_versions(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app(cx);
    for part in [stable(), QuiverPart::Desktop.namespace().to_owned()] {
        know(&core, &part);
    }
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
    (app, core)
}

pub fn core_settings(
    app: Entity<AppModel>,
    cx: &mut TestAppContext,
) -> Entity<CoreSettings> {
    cx.new(|cx| CoreSettings::new(app, cx))
}

impl CoreSettings {
    pub fn send_through(
        &mut self,
        raw: Arc<dyn RawFetch>,
        cx: &App,
    ) {
        let model = self.app.read(cx);
        let (host, api) = (model.services.host.clone(), model.services.api.clone());
        self.patches = ConfigPatches::to_host(host, raw.clone(), api, model.handle());
        self.raw = raw;
    }
}
