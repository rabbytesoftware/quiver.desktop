use std::sync::Arc;
use std::time::Duration;

use gpui::{point, px, Modifiers, MouseButton, TestAppContext};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::core_api::{ApiResult, Method};
use quiver_state::domain::{ArrowDetail, ArrowState, RuntimeUpdate, LOCAL_CONNECTION_ID};
use quiver_state::library::tree::{Folder, TreeNode};
use quiver_ui::{AlertAnswer, AlertRequest, AlertRole, ToastKind};
use serde_json::json;
use tokio::sync::Semaphore;

use super::card_beside::{CARD, PAGE};
use super::hand::{at, carry, is_at_rest, let_go};
use super::rig::{catalog, Rig, ROW_OF_GAME};
use crate::model::AppModel;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::removal::REMOVAL_MODAL;
use crate::views::sidebar::testing::record;
use crate::views::starting::testing::{
    is_not_installed, wait_for, GAME, GAME_PATH, UNINSTALL_GAME,
};
use crate::views::starting::{ask_and_remove, remove_from, start, AskedFrom, RemovalAsked};

const ROWS_ARRIVE: Duration = Duration::from_millis(320);
const NEW: &str = "github.com/acme/new";
const NEW_ROW: &str = "github.com/acme/new@stable";
const ROW_OF_NEW: &str = "sidebar.row.github.com/acme/new@stable";
const NEW_ROW_PATH: &str = "/v0/arrow/github.com%2Facme%2Fnew%40stable";
const MAPS: &str = "github.com/acme/maps@stable";
const SKINS: &str = "github.com/acme/skins@stable";
const NEW_PATH: &str = "/v0/arrow/github.com%2Facme%2Fnew";
const NEW_MANIFEST: &str = "/v0/arrow/github.com%2Facme%2Fnew/manifest";
const ANOTHER_HOST: &str = "lab";
const FOLDER_ROW: &str = "sidebar.folder.f";
const ROW_OF_MAPS: &str = "sidebar.row.github.com/acme/maps@stable";
const DIMMED_FOLD: &str = "row-fold-dragged";
const SETTINGS: &str = "arrow.settings";

fn folder(arrows: &[&str]) -> TreeNode {
    TreeNode::Folder(Folder {
        id: "f".into(),
        name: "F".into(),
        open: true,
        arrows: arrows.iter().map(|arrow| (*arrow).into()).collect(),
    })
}

async fn added_to_the_folder(cx: &mut TestAppContext) -> Rig<'_> {
    let mut rig = Rig::new(NEW, "New", cx).await;
    let detail = json!({
        "namespace": NEW, "name": "New", "description": "", "tags": null,
        "state": "absent", "user_installed": false
    });
    rig.core.route(Method::Get, NEW_PATH, detail);
    let manifest = json!({
        "namespace": NEW, "name": "New", "tags": null, "variables": [], "targets": {},
        "manifest": {}
    });
    rig.core.route(Method::Get, NEW_MANIFEST, manifest);
    rig.core.route_status(Method::Post, NEW_PATH, 201, None);
    rig.drop_card_at(FOLDER_ROW);
    rig.core.wait_call(Method::Post, NEW_PATH).await;
    let app = rig.app.clone();
    wait_for(&app, rig.cx, |app| app.toast().is_some()).await;
    rig
}

#[gpui::test]
async fn a_newer_get_takes_the_place_of_a_drop_that_still_waits(cx: &mut TestAppContext) {
    let rig = added_to_the_folder(cx).await;
    let request = StartRequest::new(LOCAL_CONNECTION_ID, NEW, Action::Install);
    let app = rig.app.clone();
    rig.cx.update(|_, cx| start(&app, request, cx));
    rig.app
        .read_with(rig.cx, |app, _| catalog(app, &[GAME, NEW_ROW]));
    rig.cx.run_until_parked();
    assert_eq!(
        rig.nodes(),
        [folder(&[]), TreeNode::arrow(GAME), TreeNode::arrow(NEW_ROW)]
    );
}

#[gpui::test]
async fn a_row_that_was_never_lifted_is_not_asked_about(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.lists(&[(GAME, None), (NEW_ROW, None)]);
    rig.cx.executor().advance_clock(ROWS_ARRIVE);
    rig.cx.update(|window, _| window.refresh());
    rig.cx.run_until_parked();
    let edge = rig.cx.debug_bounds(ROW_OF_GAME).unwrap();
    let from = point(edge.right() - px(0.5), edge.center().y);
    let to = from + point(px(7.0), px(0.0));
    assert_eq!(
        rig.cx.debug_bounds(PAGE).unwrap().left(),
        edge.right() + px(6.0)
    );
    rig.cx
        .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    super::hand::move_to(to, rig.cx);
    let_go(to, rig.cx);
    rig.leave_on_the_page(ROW_OF_NEW);
    alert.asked().await;
    let asked = alert.question().map(|question| question.title);
    assert_eq!(asked, Some("Uninstall new?".into()));
    assert_eq!(rig.core.calls_to(Method::Get, GAME_PATH), 0);
}

#[gpui::test]
async fn a_card_adds_its_arrow_where_it_is_dropped(cx: &mut TestAppContext) {
    let rig = added_to_the_folder(cx).await;
    assert_eq!(rig.toast().as_deref(), Some("Added New to your Library."));
    assert_eq!(rig.nodes(), [folder(&[]), TreeNode::arrow(GAME)]);
    rig.app.read_with(rig.cx, |app, _| {
        app.services.library.enter(ANOTHER_HOST);
        catalog(app, &[NEW_ROW]);
        let library = &app.services.library;
        library.edit(|tree| tree.nodes.push(TreeNode::arrow(NEW_ROW)));
    });
    rig.cx.run_until_parked();
    rig.app.read_with(rig.cx, |app, _| {
        app.services.library.enter(LOCAL_CONNECTION_ID);
        catalog(app, &[GAME, NEW_ROW]);
    });
    rig.cx.run_until_parked();
    assert_eq!(rig.nodes(), [folder(&[NEW_ROW]), TreeNode::arrow(GAME)]);
}

#[gpui::test]
async fn a_card_of_the_library_moves_its_row_and_says_so(cx: &mut TestAppContext) {
    let mut rig = Rig::new("github.com/acme/game", "Game", cx).await;
    assert_eq!(rig.nodes(), [folder(&[]), TreeNode::arrow(GAME)]);
    rig.drop_card_at(FOLDER_ROW);
    assert_eq!(
        rig.toast().as_deref(),
        Some("Game is already in your Library.")
    );
    assert_eq!(rig.nodes(), [folder(&[GAME])]);
    assert_eq!(rig.core.calls(), Vec::new());
}

#[gpui::test]
async fn each_row_left_on_the_page_is_asked_about_once(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.app.read_with(rig.cx, |app, _| {
        catalog(app, &[GAME, NEW_ROW]);
        let named = [record(GAME, "Game"), record(NEW_ROW, "New")];
        app.services.arrows.set_catalog(&named);
        for row in [GAME, NEW_ROW] {
            app.services.arrows.apply_runtime_update(RuntimeUpdate {
                namespace: row.into(),
                state: ArrowState::Absent,
                ..RuntimeUpdate::default()
            });
        }
    });
    rig.cx.run_until_parked();
    let answers = Arc::new(Semaphore::new(0));
    for (path, namespace) in [(GAME_PATH, GAME), (NEW_ROW_PATH, NEW_ROW)] {
        let answers = answers.clone();
        rig.core.route_fn(Method::Get, path, move |_| {
            let answers = answers.clone();
            async move {
                answers.acquire().await.unwrap().forget();
                let data = json!({
                    "namespace": namespace, "name": namespace, "description": "",
                    "tags": null, "state": "absent", "user_installed": true
                });
                Ok(ApiResult {
                    status: 200,
                    data: Some(data),
                })
            }
        });
    }
    for row in [ROW_OF_GAME, ROW_OF_GAME, ROW_OF_NEW] {
        rig.leave_on_the_page(row);
    }
    answers.add_permits(3);
    let mut asked = Vec::new();
    for _ in 0..2 {
        alert.asked().await;
        asked.push(alert.question().unwrap().title.to_string());
        alert.answer(AlertAnswer::Cancel, rig.cx);
    }
    asked.sort();
    assert_eq!(asked, ["Remove Game?", "Remove New?"]);
    rig.cx.run_until_parked();
    assert_eq!(alert.question(), None);
}

#[gpui::test]
async fn a_card_in_other_capitals_finds_its_row(cx: &mut TestAppContext) {
    let mut rig = Rig::new("GitHub.com/Acme/Game", "Game", cx).await;
    rig.drop_card_at(FOLDER_ROW);
    assert_eq!(
        rig.toast().as_deref(),
        Some("Game is already in your Library.")
    );
    assert_eq!(rig.nodes(), [folder(&[GAME])]);
    assert_eq!(rig.core.calls(), Vec::new());
}

#[gpui::test]
async fn a_card_of_a_listed_extension_only_says_so(cx: &mut TestAppContext) {
    let mut rig = Rig::new(MAPS, "Maps", cx).await;
    rig.lists(&[(GAME, None), (MAPS, Some(GAME))]);
    let before = rig.nodes();
    let (from, over) = (at(CARD, 0.5, rig.cx), at(FOLDER_ROW, 0.5, rig.cx));
    carry(from, over, rig.cx);
    assert_eq!(super::hand::mark_in(&rig.sidebar, rig.cx), None);
    let_go(over, rig.cx);
    assert_eq!(
        rig.toast().as_deref(),
        Some("Maps is already in your Library.")
    );
    assert_eq!(rig.nodes(), before);
}

fn is_asking_in_a_dialog(app: &AppModel) -> bool {
    app.modals.is_open(REMOVAL_MODAL)
}

#[gpui::test]
async fn two_apps_with_extensions_are_asked_about_one_after_the_other(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.lists(&[
        (GAME, None),
        (MAPS, Some(GAME)),
        (NEW_ROW, None),
        (SKINS, Some(NEW_ROW)),
    ]);
    let app = rig.app.clone();
    for row in [ROW_OF_GAME, ROW_OF_NEW] {
        rig.leave_on_the_page(row);
    }
    for _ in 0..2 {
        wait_for(&app, rig.cx, is_asking_in_a_dialog).await;
        app.update(rig.cx, |app, cx| app.close_modal(REMOVAL_MODAL, cx));
    }
    rig.cx.run_until_parked();
    assert!(!app.read_with(rig.cx, |app, _| is_asking_in_a_dialog(app)));
    assert_eq!(alert.question(), None);
}

fn asks_like_a_dropped_row(
    rig: &mut Rig<'_>,
    arrow: &str,
) {
    let app = rig.app.clone();
    let detail = ArrowDetail {
        namespace: arrow.into(),
        state: ArrowState::Ready,
        user_installed: true,
        ..ArrowDetail::default()
    };
    rig.cx.update(|window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        let kind = Removal::Uninstall;
        let asked = RemovalAsked { detail, kind, from };
        ask_and_remove(&app, move |_| Some(asked), window, cx).detach();
    });
    rig.cx.run_until_parked();
}

#[gpui::test]
async fn an_alert_waits_for_the_dialog_before_it(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.lists(&[(GAME, None), (MAPS, Some(GAME)), (NEW_ROW, None)]);
    let app = rig.app.clone();
    rig.leave_on_the_page(ROW_OF_GAME);
    wait_for(&app, rig.cx, is_asking_in_a_dialog).await;
    asks_like_a_dropped_row(&mut rig, NEW_ROW);
    assert_eq!(alert.question(), None);
    app.update(rig.cx, |app, cx| app.close_modal(REMOVAL_MODAL, cx));
    alert.asked().await;
    let asked = alert.question().map(|question| question.title);
    assert_eq!(asked, Some("Uninstall new?".into()));
}

#[gpui::test]
async fn a_yes_on_another_host_removes_nothing_there(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    is_not_installed(&rig.core);
    rig.leave_the_row_on_the_page();
    alert.asked().await;
    rig.app
        .read_with(rig.cx, |app, _| app.services.host.enter(ANOTHER_HOST));
    alert.answer(AlertAnswer::Go, rig.cx);
    let line = "Couldn't remove Game from your library. Another host is in use.";
    let told = rig.app.read_with(rig.cx, |app, _| app.toast());
    assert_eq!(told, Some((ToastKind::Error, line.into())));
    assert_eq!(rig.core.calls_to(Method::Delete, GAME_PATH), 0);
}

#[gpui::test]
async fn a_card_that_is_let_go_beside_the_list_adds_nothing(cx: &mut TestAppContext) {
    let rig = Rig::new(NEW, "New", cx).await;
    let from = at(CARD, 0.5, rig.cx);
    for to in [at("sidebar.search", 0.5, rig.cx), at(PAGE, 0.5, rig.cx)] {
        carry(from, to, rig.cx);
        let_go(to, rig.cx);
        assert_eq!((rig.toast(), rig.core.calls()), (None, Vec::new()));
    }
}

fn question(
    title: &str,
    message: &str,
    go: &str,
) -> AlertRequest {
    AlertRequest {
        title: title.to_owned().into(),
        message: message.to_owned().into(),
        cancel: "Cancel".into(),
        go: go.to_owned().into(),
        role: AlertRole::Destructive,
    }
}

#[gpui::test]
async fn a_row_on_the_page_asks_to_leave_the_library(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    is_not_installed(&rig.core);
    rig.leave_the_row_on_the_page();
    alert.asked().await;
    let deletes = "Its files and saved settings will be deleted.";
    assert_eq!(
        alert.question(),
        Some(question("Remove Game?", deletes, "Remove"))
    );
    assert_eq!(rig.core.calls_to(Method::Delete, GAME_PATH), 0);
    alert.answer(AlertAnswer::Go, rig.cx);
    rig.core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
async fn an_installed_row_on_the_page_asks_for_the_uninstall(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.is_ready();
    let before = rig.nodes();
    for (answer, turns_to) in [
        (AlertAnswer::Cancel, ArrowState::Ready),
        (AlertAnswer::Go, ArrowState::Running),
    ] {
        rig.leave_the_row_on_the_page();
        alert.asked().await;
        assert_eq!(
            alert.question(),
            Some(question("Uninstall Game?", "", "Uninstall"))
        );
        rig.turns(turns_to);
        alert.answer(answer, rig.cx);
        assert_eq!(
            rig.core.calls_to(Method::Post, UNINSTALL_GAME),
            0,
            "{turns_to:?}"
        );
        assert_eq!(rig.nodes(), before);
    }
    rig.turns(ArrowState::Ready);
    rig.leave_the_row_on_the_page();
    alert.asked().await;
    alert.answer(AlertAnswer::Go, rig.cx);
    rig.core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn a_card_held_over_the_empty_library_lands_at_its_end(cx: &mut TestAppContext) {
    let rig = Rig::new(NEW, "New", cx).await;
    rig.app.read_with(rig.cx, |app, _| {
        catalog(app, &[]);
        app.services.library.edit(|tree| tree.remove_folder("f"));
    });
    rig.cx.run_until_parked();
    let (from, over) = (at(CARD, 0.5, rig.cx), at("sidebar.empty", 0.5, rig.cx));
    carry(from, over, rig.cx);
    let mark = super::hand::mark_in(&rig.sidebar, rig.cx);
    assert_eq!(mark, Some(quiver_state::sidebar::DropMark::AfterTheRows));
    let_go(point(px(-10.0), px(-10.0)), rig.cx);
    assert!(is_at_rest(&rig.sidebar, rig.cx));
}

#[gpui::test]
async fn a_card_of_a_listed_app_dims_its_unfolded_extensions(cx: &mut TestAppContext) {
    let mut rig = Rig::new("github.com/acme/game", "Game", cx).await;
    rig.lists(&[(GAME, None), (MAPS, Some(GAME))]);
    assert_eq!(rig.cx.debug_bounds(DIMMED_FOLD), None);
    carry(at(CARD, 0.5, rig.cx), at(FOLDER_ROW, 0.5, rig.cx), rig.cx);
    let extension = at(ROW_OF_MAPS, 0.5, rig.cx);
    let dimmed = rig.cx.debug_bounds(DIMMED_FOLD).unwrap();
    assert!(dimmed.contains(&extension));
}

#[gpui::test]
async fn a_card_of_another_host_does_nothing(cx: &mut TestAppContext) {
    let rig = Rig::with_a_card_of(ANOTHER_HOST, "github.com/acme/game", "Game", cx).await;
    let before = rig.nodes();
    carry(at(CARD, 0.5, rig.cx), at(FOLDER_ROW, 0.5, rig.cx), rig.cx);
    let dimmed = |rig: &Rig<'_>| {
        rig.sidebar
            .read_with(rig.cx, |sidebar, _| sidebar.drag.dimmed.clone())
    };
    assert_eq!(dimmed(&rig), None);
    let_go(at(FOLDER_ROW, 0.5, rig.cx), rig.cx);
    assert_eq!((rig.toast(), rig.nodes()), (None, before));
    assert_eq!(rig.core.calls(), Vec::new());
}

fn is_removed_in_settings(
    rig: &mut Rig<'_>,
    arrow: &str,
) {
    let app = rig.app.clone();
    rig.cx.update(|window, cx| {
        let from = AskedFrom::dialog_of_the_arrow(app.read(cx), SETTINGS);
        remove_from(&app, arrow, Removal::RemoveFromLibrary, from, window, cx);
    });
    rig.cx.run_until_parked();
}

#[gpui::test]
async fn a_question_from_settings_waits_for_the_one_of_a_dropped_row(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.lists(&[(GAME, None), (NEW_ROW, None), (SKINS, Some(NEW_ROW))]);
    let app = rig.app.clone();
    rig.leave_on_the_page(ROW_OF_GAME);
    alert.asked().await;
    is_removed_in_settings(&mut rig, NEW_ROW);
    assert!(!app.read_with(rig.cx, |app, _| is_asking_in_a_dialog(app)));
    alert.answer(AlertAnswer::Cancel, rig.cx);
    wait_for(&app, rig.cx, is_asking_in_a_dialog).await;
}

#[gpui::test]
async fn a_dropped_row_waits_for_the_question_from_settings(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.lists(&[(GAME, None), (MAPS, Some(GAME)), (NEW_ROW, None)]);
    let app = rig.app.clone();
    is_removed_in_settings(&mut rig, NEW_ROW);
    let asked = |alert: &AlertInHand| alert.question().map(|asked| asked.title.to_string());
    assert_eq!(asked(&alert).as_deref(), Some("Remove new?"));
    asks_like_a_dropped_row(&mut rig, GAME);
    assert!(!app.read_with(rig.cx, |app, _| is_asking_in_a_dialog(app)));
    alert.answer(AlertAnswer::Cancel, rig.cx);
    wait_for(&app, rig.cx, is_asking_in_a_dialog).await;
}

#[gpui::test]
async fn a_question_that_waited_too_long_is_not_asked(cx: &mut TestAppContext) {
    let alert = cx.update(AlertInHand::install);
    let mut rig = Rig::new(NEW, "New", cx).await;
    rig.lists(&[(GAME, None), (NEW_ROW, None)]);
    is_removed_in_settings(&mut rig, GAME);
    is_removed_in_settings(&mut rig, NEW_ROW);
    rig.lists(&[(GAME, None)]);
    alert.answer(AlertAnswer::Cancel, rig.cx);
    assert_eq!(alert.question(), None);
}
