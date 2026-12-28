use quiver_state::core_api::ApiResult;
use quiver_ui::{AlertAnswer, AlertRequest, AlertRole};

use super::*;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::refused::testing::{is_asked_or_told, is_told_alone};

#[gpui::test]
async fn a_refused_start_is_told_in_an_alert_and_not_on_the_banner(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    rig.core
        .route_error(Method::Post, START_GAME, 500, "no room left");
    press(rig.window, "arrow.action.start");
    let (title, reason) = ("Couldn't start game", "No room left.");
    is_told_alone(&rig.app, &alert, title, reason, rig.window).await;
    assert_eq!(rig.shown().notice, None);
}

#[gpui::test]
async fn a_refused_install_leaves_no_row_and_no_notice(cx: &mut TestAppContext) {
    const INSTALL_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/install";
    let absent = json!({"state": "absent", "user_installed": false});
    let rig = page_shown(&NOT_KEPT, absent, cx).await;
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    let (core, listed) = (rig.core.clone(), rig.core.clone());
    rig.core.route_fn(Method::Post, &path_of(GAME), move |_| {
        let kept = json!({"state": "absent", "user_installed": true, "installed_at": null});
        serve(&listed, GAME, kept);
        async {
            Ok(ApiResult {
                status: 201,
                data: None,
            })
        }
    });
    core.answer_downloads(&json!({"paused": false, "jobs": []}));
    core.route_status(Method::Delete, &path_of(GAME), 204, None);
    core.route_error(Method::Post, INSTALL_GAME, 422, "no room left");
    press(rig.window, "arrow.action.install");
    is_asked_or_told(&rig.app, &alert, rig.window).await;
    assert_eq!(core.calls_to(Method::Delete, &path_of(GAME)), 1);
    let (title, reason) = ("Couldn't install game", "No room left.");
    is_told_alone(&rig.app, &alert, title, reason, rig.window).await;
    assert_eq!(rig.shown().notice, None);
}

async fn refused_and_never_sent(
    said_by_core: &str,
    picked: &str,
    cx: &mut TestAppContext,
) {
    let absent =
        |named: &str| json!({"state": "absent", "user_installed": false, "namespace": named});
    let rig = page_shown(&NOT_KEPT, absent(said_by_core), cx).await;
    serve(&rig.core, picked, absent(picked));
    only_for_windows(&rig.core, picked);
    let install = format!("/v0/runtime/{}/install", namespace_segment(picked));
    rig.core
        .route_status(Method::Post, &path_of(picked), 201, None);
    rig.core.route_status(Method::Post, &install, 202, None);
    rig.arrow().update(rig.window, |arrow, cx| {
        arrow.pick(|picked| picked.select_channel("nightly"), cx);
    });
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    let before = route(&rig);
    press(rig.window, "arrow.action.install");
    is_asked_or_told(&rig.app, &alert, rig.window).await;
    let title = alert.notice().map(|notice| notice.title);
    assert_eq!(title, Some("Couldn't install game".into()));
    assert_eq!(rig.core.calls_to(Method::Post, &install), 0);
    assert_eq!(rig.core.calls_to(Method::Post, &path_of(picked)), 0);
    assert_eq!(route(&rig), before);
}

#[gpui::test]
async fn a_picked_version_not_made_for_the_host_is_refused_on_the_page(cx: &mut TestAppContext) {
    refused_and_never_sent(GAME, "github.com/acme/game@nightly", cx).await;
}

#[gpui::test]
async fn a_picked_version_core_spells_in_its_own_way_stays_on_the_page_too(
    cx: &mut TestAppContext
) {
    const STABLE: &str = "github.com/Acme/Game@stable";
    refused_and_never_sent(STABLE, "github.com/Acme/Game@nightly", cx).await;
}

#[gpui::test]
async fn an_arrow_not_made_for_the_host_can_only_be_added_to_the_library(cx: &mut TestAppContext) {
    const INSTALL_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/install";
    let extra = json!({"state": "absent", "user_installed": false});
    let rig = page_for_windows(&NOT_KEPT, extra, cx).await;
    rig.core
        .route_status(Method::Post, &path_of(GAME), 201, None);
    rig.core.route_status(Method::Post, INSTALL_GAME, 202, None);
    let source = |rig: &PageRig<'_>| rig.shown().notice.map(|notice| notice.source);
    assert_eq!(source(&rig), Some(NoticeSource::Unfit));
    press(rig.window, "arrow.action.install");
    rig.window.run_until_parked();
    assert_eq!(source(&rig), Some(NoticeSource::Unfit));
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, "arrow.action.add-to-library");
    is_asked_or_told(&rig.app, &alert, rig.window).await;
    let asked = AlertRequest {
        title: "Couldn't add game to your library".into(),
        message: "Not made for Linux · x86_64.".into(),
        cancel: "Cancel".into(),
        go: "Add to Library anyway".into(),
        role: AlertRole::Accept,
    };
    assert_eq!(alert.question(), Some(asked));
    assert_eq!(source(&rig), Some(NoticeSource::Unfit));
    alert.answer(AlertAnswer::Go, rig.window);
    rig.core.wait_call(Method::Post, &path_of(GAME)).await;
    assert_eq!(rig.core.calls_to(Method::Post, INSTALL_GAME), 0);
}
