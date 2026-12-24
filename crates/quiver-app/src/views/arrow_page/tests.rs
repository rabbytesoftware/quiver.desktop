use gpui::TestAppContext;
use quiver_state::arrow_details::page::{NoticeSource, PageNotice};
use quiver_state::arrow_details::reading::ReadFailure;
use quiver_state::core_api::Method;
use quiver_state::domain::{ArrowState, DownloadJob, DownloadQueue, DownloadStage, RuntimeUpdate};
use quiver_state::extensions::ExtensionsSection;
use quiver_ui::install_menu;
use serde_json::json;

use super::testing::{page_of, page_shown, path_of, PageRig};
use crate::model::{ArrowDialog, Route};
use crate::views::arrow_page::inspect_dialog::INSPECT;
use crate::views::arrow_page::settings_dialog::SETTINGS;
use crate::views::starting::testing::{
    core_app, press, wait_for, PicksTheLast, GAME, START_GAME, STOP_GAME,
};

const HOST: &str = "local";
const ALONE: [(&str, Option<&str>); 1] = [(GAME, None)];
const NOT_KEPT: [(&str, Option<&str>); 0] = [];
const INFO: &str = "arrow.preview";
const CONFIGURE: &str = "arrow.preview.configure";
const JOB: &str = "job-1";

fn turn_to(
    rig: &mut PageRig<'_>,
    state: ArrowState,
) {
    rig.app.update(rig.window, |model, _| {
        model.services.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state,
            ..RuntimeUpdate::default()
        });
    });
    rig.window.run_until_parked();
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
async fn a_failed_download_is_closed_on_this_computer(cx: &mut TestAppContext) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    queue(&mut rig, DownloadStage::Failed);
    let source = rig.shown().notice.map(|notice: PageNotice| notice.source);
    assert_eq!(source, Some(NoticeSource::Job(JOB.into())));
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
        .read_with(rig.window, |arrow, _| arrow.failure().cloned());
    assert!(matches!(failure, Some(ReadFailure::Refused(_))));
    super::testing::serve(&rig.core, GAME, json!({}));
    press(rig.window, "arrow.missing.retry");
    wait_for(&rig.arrow(), rig.window, |arrow| arrow.page().is_some()).await;
}
