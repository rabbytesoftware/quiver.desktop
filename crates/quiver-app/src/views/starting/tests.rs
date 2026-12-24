use gpui::TestAppContext;
use quiver_state::arrow_app::ArrowWindowsState;
use quiver_state::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
use quiver_state::consent::ConsentQuestion;
use quiver_state::core_api::Method;
use quiver_state::domain::{ArrowState, RuntimeUpdate};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::Error;

use super::testing::{core_app, wait_model, GAME, START_GAME, STOP_GAME};
use super::*;
use crate::model::Route;
use crate::views::consent::CONSENT_MODAL;

const APP: &str = "github.com/char2cs/crowbar";
const JIRA: &str = "github.com/acme/crowbar-jira@stable";
const UNINSTALL_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/uninstall";

fn starting_here(namespace: &str) -> ArrowWindowsState {
    let mut hosting = ArrowWindowsState::default();
    hosting.started_here(namespace);
    hosting
}

fn question() -> ConsentQuestion {
    ConsentQuestion {
        arrow: "Game".into(),
        action: Action::Start,
        groups: Vec::new(),
        permissions: Vec::new(),
    }
}

fn page_of(namespace: &str) -> Route {
    Route::Arrow {
        namespace: namespace.into(),
    }
}

#[gpui::test]
fn each_answer_leads_where_it_should(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx);
    let game_page = page_of("github.com/acme/game");
    let nothing_started = ArrowWindowsState::default();
    let release = ReleaseFailure {
        kind: ReleaseResolveErrorKind::Offline,
        detail: String::new(),
    };
    for (answer, route, asks, hosting) in [
        (
            Ok(StartAnswer::Sent),
            Route::Home,
            false,
            starting_here(GAME),
        ),
        (
            Ok(StartAnswer::UpToDate),
            Route::Home,
            false,
            nothing_started.clone(),
        ),
        (
            Ok(StartAnswer::AskConsent(question())),
            Route::Home,
            true,
            nothing_started.clone(),
        ),
        (
            Ok(StartAnswer::OpenParent(APP.into())),
            page_of(APP),
            false,
            nothing_started.clone(),
        ),
        (
            Ok(StartAnswer::OtherPlatform("linux/amd64".into())),
            game_page.clone(),
            false,
            nothing_started.clone(),
        ),
        (
            Ok(StartAnswer::FixValues(Vec::new())),
            game_page.clone(),
            false,
            nothing_started.clone(),
        ),
        (
            Ok(StartAnswer::ReleaseFailed(release)),
            game_page,
            false,
            nothing_started.clone(),
        ),
        (Err(Error::HostChanged), Route::Home, false, nothing_started),
    ] {
        let case = format!("{answer:?}");
        app.update(cx, |model, cx| {
            model.navigate(Route::Home, cx);
            model.close_modal(CONSENT_MODAL, cx);
            model.hosting = starting_here(GAME);
            let request = StartRequest::new("local", GAME, Action::Start);
            finish(model, request, answer, cx);
            let is_asking = model.modals.is_open(CONSENT_MODAL);
            assert_eq!(
                (model.route(), is_asking, &model.hosting),
                (&route, asks, &hosting),
                "{case}"
            );
        });
    }
}

#[gpui::test]
async fn a_start_that_needs_consent_asks_and_sends_nothing(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    cx.update(|cx| run(&app, GAME, ArrowActionKind::Execute, cx));
    wait_model(&app, cx, |model| model.modals.is_open(CONSENT_MODAL)).await;
    assert_eq!(core.calls_to(Method::Post, START_GAME), 0);
    app.read_with(cx, |model, _| {
        assert_eq!(model.hosting, ArrowWindowsState::default());
    });
}

#[gpui::test]
async fn a_stop_is_sent_and_is_no_start_of_a_window(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    cx.update(|cx| run(&app, GAME, ArrowActionKind::Stop, cx));
    app.read_with(cx, |model, _| {
        assert_eq!(model.hosting, ArrowWindowsState::default());
    });
    core.wait_call(Method::Post, STOP_GAME).await;
}

#[gpui::test]
async fn uninstalling_is_sent_for_an_arrow_without_extensions(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    cx.update(|cx| run(&app, GAME, ArrowActionKind::Uninstall, cx));
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
fn uninstalling_an_app_with_extensions_opens_its_page(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    let owned = format!("{APP}@stable");
    app.update(cx, |model, _| {
        let row = |namespace: &str, parent: Option<String>| ArrowCatalogRecord {
            namespace: namespace.into(),
            parent,
            ..ArrowCatalogRecord::default()
        };
        let arrows = &model.services.arrows;
        arrows.show_rows(&[row(&owned, None), row(JIRA, Some(owned.clone()))]);
        arrows.seed_initial_state(RuntimeUpdate {
            namespace: JIRA.into(),
            state: ArrowState::Ready,
            ..RuntimeUpdate::default()
        });
    });
    cx.update(|cx| run(&app, &owned, ArrowActionKind::Uninstall, cx));
    app.read_with(cx, |model, _| assert_eq!(model.route(), &page_of(APP)));
    assert_eq!(core.calls(), []);
}
