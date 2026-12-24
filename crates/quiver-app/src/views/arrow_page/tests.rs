use gpui::{Entity, TestAppContext, VisualTestContext};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::page::{NoticeAction, NoticeSource, PageNotice};
use quiver_state::arrow_details::reading::ReadFailure;
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::arrow_details::tries::ClosedRun;
use quiver_state::core_api::Method;
use quiver_state::domain::{
    ArrowState, ConnectionStatus, DownloadJob, DownloadQueue, DownloadStage, LastReturn, Outcome,
    RuntimeUpdate,
};
use quiver_state::extensions::ExtensionsSection;
use quiver_state::namespace::namespace_segment;
use quiver_ui::install_menu;
use serde_json::json;

use super::testing::{only_for_windows, page_of, page_shown, path_of, serve, PageRig};
use crate::model::{AppModel, ArrowDialog, Route};
use crate::views::arrow_page::inspect_dialog::INSPECT;
use crate::views::arrow_page::settings_dialog::SETTINGS;
use crate::views::starting::testing::{
    core_app, press, press_key, wait_for, PageAndModals, PicksTheLast, GAME, START_GAME, STOP_GAME,
    UNINSTALL_GAME,
};

const HOST: &str = "local";
const ALONE: [(&str, Option<&str>); 1] = [(GAME, None)];
const NOT_KEPT: [(&str, Option<&str>); 0] = [];
const INFO: &str = "arrow.preview";
const CONFIGURE: &str = "arrow.preview.configure";
const JOB: &str = "job-1";
const PLACE_OF_THE_MAIN_ACTION: usize = 2;
const PLACE_OF_SETTINGS: usize = 4;

fn turn_to(
    rig: &mut PageRig<'_>,
    state: ArrowState,
) {
    turn(&rig.app, state, rig.window);
}

fn turn(
    app: &Entity<AppModel>,
    state: ArrowState,
    window: &mut VisualTestContext,
) {
    app.read_with(window, |model, _| {
        model.services.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state,
            ..RuntimeUpdate::default()
        });
    });
    window.run_until_parked();
}

fn is_open(
    rig: &PageRig<'_>,
    dialog: &str,
) -> bool {
    rig.app
        .read_with(rig.window, |model, _| model.modals.is_open(dialog))
}

fn has_preview(rig: &PageRig<'_>) -> bool {
    rig.page
        .read_with(rig.window, |page, _| page.preview.is_open())
}

fn route(rig: &PageRig<'_>) -> Route {
    rig.app
        .read_with(rig.window, |model, _| model.route().clone())
}

fn queue(
    rig: &mut PageRig<'_>,
    stage: DownloadStage,
) {
    let job = DownloadJob {
        id: JOB.into(),
        namespace: GAME.into(),
        stage,
        position: Some(0),
        ..DownloadJob::default()
    };
    let queue = DownloadQueue {
        jobs: vec![job],
        ..DownloadQueue::default()
    };
    rig.app.update(rig.window, |model, _| {
        model.services.downloads.set_queue(HOST, queue);
    });
    rig.window.run_until_parked();
}

#[gpui::test]
async fn the_main_action_and_stop_are_sent(cx: &mut TestAppContext) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    press(rig.window, "arrow.action.start");
    rig.core.wait_call(Method::Post, START_GAME).await;
    turn_to(&mut rig, ArrowState::Running);
    press(rig.window, "arrow.action.stop");
    rig.core.wait_call(Method::Post, STOP_GAME).await;
}

fn on_the_page_by_keyboard<'a>(
    rig: &'a mut PageRig<'_>,
    place: usize,
) -> &'a mut VisualTestContext {
    let window = PageAndModals::in_a_window(rig.page.clone(), rig.app.clone(), rig.window);
    (0..place).for_each(|_| window.update(|window, _| window.focus_next()));
    window.run_until_parked();
    window
}

#[gpui::test]
async fn a_start_that_became_a_stop_under_a_dialog_is_not_pressed(cx: &mut TestAppContext) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    let (app, page, core) = (rig.app.clone(), rig.page.clone(), rig.core.clone());
    let window = on_the_page_by_keyboard(&mut rig, PLACE_OF_THE_MAIN_ACTION);
    page.update(window, |page, cx| {
        page.open_settings(SettingsSection::General, cx);
    });
    window.run_until_parked();
    turn(&app, ArrowState::Running, window);
    app.update(window, |app, cx| app.close_modal(SETTINGS, cx));
    window.run_until_parked();
    press_key(window, "enter");
    press_key(window, "enter");
    assert_eq!(core.calls_to(Method::Post, STOP_GAME), 0);
    window.simulate_keystrokes("tab");
    press_key(window, "enter");
    core.wait_call(Method::Post, STOP_GAME).await;
}

#[gpui::test]
async fn after_an_uninstall_the_keyboard_is_on_settings_and_not_on_install(
    cx: &mut TestAppContext
) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    let (app, core) = (rig.app.clone(), rig.core.clone());
    let window = on_the_page_by_keyboard(&mut rig, PLACE_OF_SETTINGS);
    let is_asked = |app: &AppModel| app.modals.is_open(SETTINGS);
    press_key(window, "enter");
    assert!(app.read_with(window, |app, _| is_asked(app)));
    press(window, "arrow.settings.uninstall");
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
    turn(&app, ArrowState::Absent, window);
    assert!(!app.read_with(window, |app, _| is_asked(app)));
    press_key(window, "enter");
    assert!(app.read_with(window, |app, _| is_asked(app)));
}

#[gpui::test]
async fn the_menu_of_a_running_arrow_restarts_it(cx: &mut TestAppContext) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
    turn_to(&mut rig, ArrowState::Running);
    press(rig.window, "arrow.more");
    rig.core.wait_call(Method::Post, STOP_GAME).await;
}

#[gpui::test]
async fn the_steps_open_and_close_with_the_same_button(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    for expected in [true, false, true] {
        press(rig.window, INFO);
        rig.window.run_until_parked();
        assert_eq!(has_preview(&rig), expected);
    }
    rig.window.simulate_keystrokes("escape");
    assert!(!has_preview(&rig));
}

#[gpui::test]
async fn configure_opens_the_variables_and_closes_the_steps(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    press(rig.window, INFO);
    rig.window.run_until_parked();
    press(rig.window, CONFIGURE);
    assert!(!has_preview(&rig));
    assert!(is_open(&rig, SETTINGS));
}

#[gpui::test]
async fn the_dialogs_open_from_the_row_below_the_banner(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    for (button, dialog) in [
        ("arrow.open-settings", SETTINGS),
        ("arrow.open-inspect", INSPECT),
    ] {
        assert!(!is_open(&rig, dialog), "{dialog}");
        press(rig.window, button);
        assert!(is_open(&rig, dialog), "{dialog}");
    }
}

#[gpui::test]
async fn a_dialog_asked_for_from_a_list_opens_over_the_page(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    for (asked, dialog) in [
        (ArrowDialog::Settings, SETTINGS),
        (ArrowDialog::Inspect, INSPECT),
    ] {
        rig.app.update(rig.window, |model, cx| {
            model.open_arrow(GAME, Some(asked), cx);
        });
        rig.window.run_until_parked();
        assert!(is_open(&rig, dialog), "{dialog}");
        let left = rig
            .app
            .update(rig.window, |model, _| model.take_dialog(GAME));
        assert_eq!(left, None);
    }
}

#[gpui::test]
async fn a_dialog_waits_until_the_arrow_is_read(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    let (app, core) = (rig.app.clone(), rig.core.clone());
    app.update(rig.window, |model, cx| {
        model.navigate(Route::Home, cx);
        model.open_arrow(GAME, Some(ArrowDialog::Settings), cx);
    });
    let asked = page_of(app, core, GAME, rig.window);
    wait_for(&asked.app, asked.window, |model| {
        model.modals.is_open(SETTINGS)
    })
    .await;
}

#[gpui::test]
async fn a_refused_start_is_said_until_it_is_closed(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    rig.core
        .route_error(Method::Post, START_GAME, 500, "no room left");
    press(rig.window, "arrow.action.start");
    wait_for(&rig.arrow(), rig.window, |arrow| {
        arrow.page().is_some_and(|page| page.notice.is_some())
    })
    .await;
    rig.window.run_until_parked();
    let notice = rig.shown().notice.unwrap();
    assert_eq!(notice.source, NoticeSource::Try);
    assert!(notice.line.ends_with("no room left"), "{}", notice.line);
    press(rig.window, "arrow.notice.close");
    rig.window.run_until_parked();
    assert_eq!(rig.shown().notice, None);
}

fn has_failed(method: &str) -> LastReturn {
    LastReturn {
        method: method.into(),
        outcome: Outcome::Failed,
        ..LastReturn::default()
    }
}

#[gpui::test]
async fn each_press_closes_the_failure_it_stands_beside(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    rig.app.update(rig.window, |model, _| {
        model.services.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state: ArrowState::Ready,
            last_return: Some(has_failed("_execute")),
            last_side_return: Some(has_failed("backup")),
            ..RuntimeUpdate::default()
        });
    });
    rig.window.run_until_parked();
    let source = |rig: &PageRig<'_>| rig.shown().notice.map(|notice| notice.source);
    for method in ["_execute", "backup"] {
        let run = ClosedRun::of(&has_failed(method));
        assert_eq!(source(&rig), Some(NoticeSource::Run(run)));
        press(rig.window, "arrow.notice.close");
        rig.window.run_until_parked();
    }
    assert_eq!(source(&rig), None);
}

fn install_anyway(arrow: &str) -> NoticeAction {
    NoticeAction::Anyway {
        action: Action::Install,
        arrow: arrow.into(),
    }
}

async fn refused_then_installed_anyway(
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
    let before = route(&rig);
    press(rig.window, "arrow.action.install");
    wait_for(&rig.arrow(), rig.window, |arrow| {
        arrow.page().is_some_and(|page| page.notice.is_some())
    })
    .await;
    rig.window.run_until_parked();
    let action = rig.shown().notice.and_then(|notice| notice.action);
    assert_eq!(action, Some(install_anyway(picked)));
    assert_eq!(route(&rig), before);
    press(rig.window, "arrow.notice.action");
    rig.core.wait_call(Method::Post, &install).await;
    assert_eq!(route(&rig), before);
}

#[gpui::test]
async fn a_picked_version_is_refused_on_the_page_and_installed_anyway(cx: &mut TestAppContext) {
    refused_then_installed_anyway(GAME, "github.com/acme/game@nightly", cx).await;
}

#[gpui::test]
async fn a_picked_version_core_spells_in_its_own_way_stays_on_the_page_too(
    cx: &mut TestAppContext
) {
    const STABLE: &str = "github.com/Acme/Game@stable";
    refused_then_installed_anyway(STABLE, "github.com/Acme/Game@nightly", cx).await;
}

#[gpui::test]
async fn install_anyway_installs_what_is_not_made_for_the_host(cx: &mut TestAppContext) {
    const INSTALL_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/install";
    let extra = json!({"state": "absent", "user_installed": false});
    let rig = page_shown(&NOT_KEPT, extra, cx).await;
    only_for_windows(&rig.core, GAME);
    rig.core
        .route_status(Method::Post, &path_of(GAME), 201, None);
    rig.core.route_status(Method::Post, INSTALL_GAME, 202, None);
    press(rig.window, "arrow.action.install");
    wait_for(&rig.arrow(), rig.window, |arrow| {
        arrow.page().is_some_and(|page| page.notice.is_some())
    })
    .await;
    rig.window.run_until_parked();
    let action = rig.shown().notice.and_then(|notice| notice.action);
    assert_eq!(action, Some(install_anyway(GAME)));
    assert_eq!(rig.core.calls_to(Method::Post, INSTALL_GAME), 0);
    press(rig.window, "arrow.notice.action");
    rig.core.wait_call(Method::Post, INSTALL_GAME).await;
}

fn set_status(
    app: &Entity<AppModel>,
    status: ConnectionStatus,
    cx: &mut TestAppContext,
) {
    app.read_with(cx, |model, _| model.services.status.set_status(status));
}

#[gpui::test]
async fn an_arrow_that_was_read_stays_while_core_is_away(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    set_status(&rig.app, ConnectionStatus::Disconnected, rig.window);
    wait_for(&rig.arrow(), rig.window, |arrow| {
        let page = arrow.page().unwrap();
        page.notice.as_ref().map(|notice| &notice.source) == Some(&NoticeSource::CoreAway)
    })
    .await;
}

#[gpui::test]
async fn an_arrow_never_read_is_read_when_core_is_back(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    serve(&core, GAME, json!({}));
    app.update(cx, |model, _| model.demo = false);
    set_status(&app, ConnectionStatus::Disconnected, cx);
    let rig = page_of(app, core, GAME, cx);
    let failure = rig
        .arrow()
        .read_with(rig.window, |arrow, _| arrow.failure());
    assert_eq!(failure, Some(ReadFailure::Refused));
    press(rig.window, "arrow.error.retry");
    press(rig.window, "arrow.error.engine");
    assert!(matches!(route(&rig), Route::Settings { .. }));
    set_status(&rig.app, ConnectionStatus::Ready, rig.window);
    wait_for(&rig.arrow(), rig.window, |arrow| arrow.page().is_some()).await;
}

#[gpui::test]
async fn a_download_is_steered_from_the_banner(cx: &mut TestAppContext) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    queue(&mut rig, DownloadStage::Downloading);
    for (button, method, path) in [
        ("arrow.job.pause", Method::Post, "/v0/download/job-1/pause"),
        ("arrow.job.cancel", Method::Delete, "/v0/download/job-1"),
    ] {
        press(rig.window, button);
        rig.core.wait_call(method, path).await;
    }
}

#[gpui::test]
async fn the_longest_row_of_buttons_stays_beside_the_art_and_on_the_card(cx: &mut TestAppContext) {
    const ROW: [&str; 5] = [
        "arrow.action.stop",
        "arrow.more",
        "progress-block",
        "arrow.job.pause",
        "arrow.job.cancel",
    ];
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, ArrowState::Running);
    queue(&mut rig, DownloadStage::Downloading);
    for (width, is_stacked) in [
        (1440.0, false),
        (1200.0, false),
        (1100.0, true),
        (800.0, true),
    ] {
        rig.in_a_window_of(width);
        let mut bounds = |id| rig.window.debug_bounds(id).unwrap();
        let (card, art) = (bounds("arrow.hero"), bounds("arrow.hero.banner"));
        assert_eq!(art.origin == card.origin, is_stacked, "{width}");
        let end = match is_stacked {
            true => card.right(),
            false => art.left(),
        };
        for id in ROW {
            let button = bounds(id);
            assert!(button.right() < end, "{width} {id}");
            assert!(button.bottom() < card.bottom(), "{width} {id}");
        }
    }
}

#[gpui::test]
async fn a_failed_download_is_closed_on_this_computer(cx: &mut TestAppContext) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    queue(&mut rig, DownloadStage::Failed);
    let source = rig.shown().notice.map(|notice: PageNotice| notice.source);
    let expected = NoticeSource::Job {
        id: JOB.into(),
        run: None,
    };
    assert_eq!(source, Some(expected));
    press(rig.window, "arrow.notice.close");
    rig.window.run_until_parked();
    assert_eq!(rig.shown().notice, None);
}

#[gpui::test]
async fn a_picked_version_is_the_one_installed(cx: &mut TestAppContext) {
    const PICKED: &str = "/v0/runtime/github.com%2Facme%2Fgame%40nightly/install";
    let extra = json!({"state": "absent", "user_installed": false});
    let rig = page_shown(&NOT_KEPT, extra, cx).await;
    rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
    press(rig.window, "arrow.version.channel");
    let arrow = rig.arrow();
    let picked = arrow.read_with(rig.window, |arrow, _| arrow.picked().selector());
    assert_eq!(picked.as_deref(), Some("nightly"));
    rig.window.run_until_parked();
    press(rig.window, "arrow.action.install");
    rig.core.wait_call(Method::Post, PICKED).await;
}

#[gpui::test]
async fn an_extension_leads_to_its_app(cx: &mut TestAppContext) {
    const APP: &str = "github.com/acme/world";
    let extra = json!({"extends": APP, "extension_type": "maps"});
    let rig = page_shown(&ALONE, extra, cx).await;
    press(rig.window, "arrow.parent");
    assert_eq!(route(&rig), Route::arrow(APP));
}

#[gpui::test]
async fn a_link_opens_in_the_browser(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    press(rig.window, "arrow.link.0");
    let opened = rig.window.opened_url();
    assert_eq!(opened.as_deref(), Some("https://github.com/acme/game"));
}

#[gpui::test]
async fn an_arrow_that_accepts_nothing_has_no_extensions(cx: &mut TestAppContext) {
    let rig = page_shown(&ALONE, json!({}), cx).await;
    assert_eq!(rig.shown().extensions, ExtensionsSection::Nothing);
}

async fn failed(
    status: u16,
    cx: &mut TestAppContext,
) -> PageRig<'_> {
    let (app, core) = core_app(cx);
    core.route_error(Method::Get, &path_of(GAME), status, "not today");
    app.update(cx, |model, _| {
        model.demo = false;
        let status = quiver_state::domain::ConnectionStatus::Ready;
        model.services.status.set_status(status);
    });
    let rig = page_of(app, core, GAME, cx);
    wait_for(&rig.arrow(), rig.window, |arrow| arrow.failure().is_some()).await;
    rig.window.run_until_parked();
    rig
}

#[gpui::test]
async fn an_arrow_nobody_knows_leads_to_discover(cx: &mut TestAppContext) {
    let rig = failed(404, cx).await;
    press(rig.window, "arrow.missing.discover");
    assert_eq!(route(&rig), Route::Home);
}

#[gpui::test]
async fn a_refused_read_can_be_tried_again(cx: &mut TestAppContext) {
    let rig = failed(500, cx).await;
    let failure = rig
        .arrow()
        .read_with(rig.window, |arrow, _| arrow.failure());
    assert_eq!(failure, Some(ReadFailure::Refused));
    serve(&rig.core, GAME, json!({}));
    press(rig.window, "arrow.error.retry");
    wait_for(&rig.arrow(), rig.window, |arrow| arrow.page().is_some()).await;
}
