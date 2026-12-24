use gpui::{AppContext, Entity, TestAppContext};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{ActionFailure, StartAnswer, StartRequest};
use quiver_state::arrow_details::release_variables::{
    ReleaseFailure, ReleaseResolveErrorKind, QUIVER_DESKTOP_NAMESPACE,
};
use quiver_state::consent::ConsentQuestion;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ArrowEntry, ArrowState, RuntimeUpdate, QUIVER_CORE_NAMESPACE};
use quiver_state::namespace::encode_uri_component;
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::settings::SettingsTab;
use quiver_state::Error;
use serde_json::json;

use super::actions::version_used;
use super::*;
use crate::model::{AppModel, Route};
use crate::views::consent::{CONFIRM, CONSENT_MODAL};
use crate::views::settings::parts::engine_actions::to_failure;
use crate::views::settings::SettingsView;
use crate::views::starting::testing::{core_app, press, wait_for, ModalsOf};

const LONG_AGO: &str = "2026-11-01T10:00:00Z";
const TODAY: &str = "2026-12-24T10:00:00Z";

fn failure(message: &str) -> ActionFailure {
    ActionFailure {
        status: None,
        message: message.into(),
    }
}

fn nightly() -> String {
    format!("{QUIVER_CORE_NAMESPACE}@nightly")
}

fn stable() -> String {
    format!("{QUIVER_CORE_NAMESPACE}@stable")
}

fn update_of(namespace: &str) -> String {
    format!("/v0/runtime/{}/update", encode_uri_component(namespace))
}

fn with_two_versions(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app(cx);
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

fn settings(
    app: Entity<AppModel>,
    cx: &mut TestAppContext,
) -> Entity<SettingsView> {
    cx.new(|cx| SettingsView::new(app, SettingsTab::Engine, cx))
}

fn request() -> StartRequest {
    StartRequest::new("local", &stable(), Action::Update)
}

fn pending_card(host: &str) -> UpdateCard {
    UpdateCard {
        host: host.into(),
        available: Some("v2".into()),
        update_pending: true,
        ..UpdateCard::default()
    }
}

#[test]
fn the_version_that_is_used_is_the_one_that_is_updated() {
    let version = |component: &str, selector: &str, used: &str| ArrowEntry {
        namespace: format!("{component}@{selector}"),
        state: ArrowState::Ready,
        last_used_at: Some(used.into()),
        ..ArrowEntry::default()
    };
    for component in [QUIVER_CORE_NAMESPACE, QUIVER_DESKTOP_NAMESPACE] {
        let versions = [
            version(component, "nightly", LONG_AGO),
            version(component, "stable", TODAY),
        ];
        let used = format!("{component}@stable");
        assert_eq!(version_used(&versions, component), used);
        assert_eq!(version_used(&[], component), component);
    }
}

#[gpui::test]
async fn the_update_is_sent_for_the_version_that_is_used(cx: &mut TestAppContext) {
    let (app, core) = with_two_versions(cx);
    let view = settings(app, cx);
    view.update(cx, |view, cx| view.run_update(Which::Core, cx));
    core.wait_call(Method::Post, &update_of(&stable())).await;
    assert_eq!(core.calls_to(Method::Post, &update_of(&nightly())), 0);
}

#[gpui::test]
fn the_card_shows_what_came_of_its_update(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx);
    let view = settings(app, cx);
    let unresolved = ReleaseFailure {
        kind: ReleaseResolveErrorKind::NoAsset,
        detail: "no build for this computer".into(),
    };
    let answered = |available: Option<&str>, update_error| UpdateCard {
        available: available.map(Into::into),
        update_pending: false,
        update_error,
        ..pending_card("local")
    };
    for (answer, expected) in [
        (Ok(StartAnswer::Sent), answered(Some("v2"), None)),
        (Ok(StartAnswer::UpToDate), answered(None, None)),
        (
            Ok(StartAnswer::ReleaseFailed(unresolved)),
            answered(Some("v2"), Some(failure("no build for this computer"))),
        ),
        (
            Err(Error::HostChanged),
            answered(Some("v2"), Some(to_failure(Error::HostChanged))),
        ),
    ] {
        view.update(cx, |view, cx| {
            view.core = pending_card("local");
            view.update_answered(Which::Core, request(), answer, cx);
            assert_eq!(view.core, expected);
        });
    }
}

#[gpui::test]
fn a_card_drops_the_answer_of_another_host(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx);
    app.update(cx, |model, _| model.services.host.enter("home-lab"));
    let view = settings(app, cx);
    view.update(cx, |view, cx| {
        view.core = pending_card("home-lab");
        view.update_answered(Which::Core, request(), Ok(StartAnswer::UpToDate), cx);
        assert_eq!(view.core, pending_card("home-lab"));
    });
}

#[gpui::test]
async fn a_failure_after_a_yes_shows_on_the_card_and_leaves_the_page_open(cx: &mut TestAppContext) {
    let (app, core) = with_two_versions(cx);
    core.route_error(Method::Post, &update_of(&stable()), 422, "no room left");
    let page = Route::Settings {
        tab: SettingsTab::Engine,
    };
    app.update(cx, |model, cx| model.navigate(page.clone(), cx));
    let view = settings(app.clone(), cx);
    let question = StartAnswer::AskConsent(ConsentQuestion {
        arrow: "Quiver Core".into(),
        action: Action::Update,
        groups: Vec::new(),
        permissions: Vec::new(),
    });
    view.update(cx, |view, cx| {
        view.update_answered(Which::Core, request(), Ok(question), cx);
    });
    let shown = app.clone();
    let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
    window.run_until_parked();
    press(window, CONFIRM);
    wait_for(&view, window, |view| view.core.update_error.is_some()).await;
    view.read_with(window, |view, _| {
        let refused = ActionFailure {
            status: Some(422),
            message: "no room left".into(),
        };
        assert_eq!(view.core.update_error, Some(refused));
    });
    app.read_with(window, |model, _| {
        assert_eq!(model.route(), &page);
        assert!(!model.modals.is_open(CONSENT_MODAL));
    });
}
