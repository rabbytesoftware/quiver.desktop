use gpui::TestAppContext;
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::core_api::Method;
use quiver_state::refused::{RefusedPress, WayOn};
use quiver_ui::{ask_first, AlertAnswer, AlertRequest, AlertRole, AlertSight, ToastKind};

use serde_json::json;

use super::testing::{notice, press, Refusals};
use super::*;
use crate::demo::testing::demo_app;
use crate::model::{ArrowDialog, Route};
use crate::views::starting::testing::{core_app, GAME, GAME_PATH};

const REASON: &str = "No room left.";
const TITLES: [&str; 3] = ["Couldn't start A", "Couldn't start B", "Couldn't start A"];

fn refuse(
    app: &Entity<AppModel>,
    presses: impl IntoIterator<Item = RefusedPress>,
    cx: &mut gpui::VisualTestContext,
) {
    app.update(cx, |model, cx| {
        for press in presses {
            model.refuse(press, cx);
        }
    });
    cx.run_until_parked();
}

fn with_a_way_on(way_on: WayOn) -> RefusedPress {
    RefusedPress {
        way_on: Some(way_on),
        ..press("Couldn't start Game")
    }
}

fn configure(host: &str) -> WayOn {
    WayOn::Configure {
        host: host.into(),
        arrow: GAME.into(),
    }
}

#[gpui::test]
async fn refusals_are_told_one_after_the_other_and_the_same_once(cx: &mut TestAppContext) {
    let app = demo_app(cx).await;
    let refusals = Refusals::of(&app, cx);
    let twice = TITLES.iter().flat_map(|title| [press(title), press(title)]);
    refuse(&app, twice, refusals.window);
    for title in TITLES {
        assert_eq!(refusals.alert.notice(), Some(notice(title, REASON)));
        assert_eq!(app.read_with(refusals.window, |app, _| app.toast()), None);
        refusals.alert.sight(AlertSight::Seen, refusals.window);
    }
    assert_eq!(refusals.alert.notice(), None);
}

#[gpui::test]
async fn a_refusal_waits_for_the_end_of_an_open_question(cx: &mut TestAppContext) {
    let app = demo_app(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let question = AlertRequest {
        title: "Remove Lab?".into(),
        message: "It is gone.".into(),
        cancel: "Cancel".into(),
        go: "Remove".into(),
        role: AlertRole::Destructive,
    };
    let asked = question.clone();
    refusals.window.update(|window, cx| {
        ask_first(asked, |_, _| {}, window, cx);
    });
    refuse(&app, [press("Couldn't start A")], refusals.window);
    let open = (refusals.alert.question(), refusals.alert.notice());
    assert_eq!(open, (Some(question), None));
    refusals.alert.answer(AlertAnswer::Cancel, refusals.window);
    refusals.is_told_alone("Couldn't start A", REASON).await;
}

#[gpui::test]
async fn what_no_alert_shows_is_told_in_a_toast_and_the_next_in_its_alert(cx: &mut TestAppContext) {
    let app = demo_app(cx).await;
    let refusals = Refusals::of(&app, cx);
    let first = with_a_way_on(configure("local"));
    refuse(
        &app,
        [first, press(TITLES[0]), press(TITLES[1])],
        refusals.window,
    );
    refusals
        .alert
        .answer(AlertAnswer::NotShown, refusals.window);
    refusals.alert.sight(AlertSight::NotShown, refusals.window);
    assert_eq!(refusals.alert.notice(), Some(notice(TITLES[1], REASON)));
    app.update(refusals.window, |model, cx| {
        for title in ["Couldn't start Game", TITLES[0]] {
            let line = format!("{title}. {REASON}");
            assert_eq!(model.toast(), Some((ToastKind::Error, line.into())));
            model.close_pinned_toast(cx);
        }
    });
}

#[gpui::test]
async fn values_that_are_wrong_lead_to_the_settings_only_when_they_are_wanted(
    cx: &mut TestAppContext
) {
    let app = demo_app(cx).await;
    let refusals = Refusals::of(&app, cx);
    let wanted = AlertRequest {
        title: "Couldn't start Game".into(),
        message: REASON.into(),
        cancel: "Cancel".into(),
        go: "Configure".into(),
        role: AlertRole::Accept,
    };
    for (answer, route, dialog) in [
        (AlertAnswer::Cancel, Route::Home, None),
        (
            AlertAnswer::Go,
            Route::arrow(GAME),
            Some(ArrowDialog::Variables),
        ),
    ] {
        refuse(&app, [with_a_way_on(configure("local"))], refusals.window);
        assert_eq!(refusals.alert.question(), Some(wanted.clone()));
        refusals.alert.answer(answer, refusals.window);
        app.update(refusals.window, |model, _| {
            assert_eq!((model.route(), model.toast()), (&route, None));
            assert_eq!(model.take_dialog(GAME), dialog);
        });
    }
}

#[gpui::test]
async fn a_way_on_that_is_for_a_host_left_meanwhile_is_told(cx: &mut TestAppContext) {
    let app = demo_app(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    refuse(&app, [with_a_way_on(configure("lab"))], refusals.window);
    refusals.alert.answer(AlertAnswer::Go, refusals.window);
    let reason = "Another host is in use.";
    refusals.is_told_alone("Couldn't start Game", reason).await;
}

#[gpui::test]
async fn anyway_adds_what_is_not_made_for_the_host(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    let refusals = Refusals::of(&app, cx);
    core.route_status(Method::Post, GAME_PATH, 201, None);
    let absent = json!({
        "namespace": GAME, "name": "Game", "description": "", "tags": null,
        "state": "absent", "user_installed": false
    });
    core.route(Method::Get, GAME_PATH, absent);
    let request = StartRequest::new("local", GAME, Action::AddToLibrary).on_any_platform();
    refuse(
        &app,
        [with_a_way_on(WayOn::Anyway(request))],
        refusals.window,
    );
    let go = refusals.alert.question().map(|question| question.go);
    assert_eq!(go, Some("Add to Library anyway".into()));
    refusals.alert.answer(AlertAnswer::Go, refusals.window);
    core.wait_call(Method::Post, GAME_PATH).await;
}
