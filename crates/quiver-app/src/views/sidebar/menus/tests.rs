use std::sync::Arc;

use gpui::{px, Bounds, Entity, Pixels, TestAppContext, VisualTestContext};
use quiver_state::core_api::{ApiError, Method};
use quiver_state::settings::{RemoteControl, SettingsTab};
use quiver_state::shell::{SidebarPresence, SidebarSide};
use quiver_ui::MenuPlace;
use serde_json::json;
use tokio::sync::Notify;

use super::MenuSubject;
use crate::model::{AppModel, ArrowDialog, Route};
use crate::shell::testing::tap;
use crate::views::arrow_page::testing::serve;
use crate::views::menus::testing::{right_click, MenuInHand};
use crate::views::refused::testing::Refusals;
use crate::views::sidebar::testing::{
    folder_names, open, open_with_core, tree_of, APP, FOLDER, OLD_FOLDER, OTHER,
};
use crate::views::starting::testing::{GAME, STOP_GAME};

const ANOTHER_HOST: &str = "lab";
const ROW_BORDER: f32 = 1.0;
const PRESSES_TO_THE_FIRST_ROW: usize = 6;
const GAME_DETAIL: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";

fn under(row: Option<Bounds<Pixels>>) -> MenuPlace {
    MenuPlace::Under(row.unwrap().inset(px(ROW_BORDER)))
}

fn choose(
    selector: &'static str,
    label: &str,
    menu: &MenuInHand,
    cx: &mut VisualTestContext,
) {
    right_click(selector, cx);
    menu.pick(label, cx);
}

#[gpui::test]
async fn the_menu_of_the_sidebar_hides_it_moves_it_and_goes_to_settings(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, _, cx) = open(cx).await;
    app.update(cx, |app, _| app.remote_control = RemoteControl::On);
    right_click("sidebar.tree", cx);
    assert_eq!(
        menu.labels(),
        [
            "Hide Sidebar",
            "New folder",
            "Settings…",
            "Remote…",
            "Sidebar on the Right"
        ]
    );
    menu.pick("Sidebar on the Right", cx);
    choose("sidebar.tree", "Hide Sidebar", &menu, cx);
    app.read_with(cx, |app, _| {
        assert_eq!(app.shell.sidebar_side, SidebarSide::Right);
        assert_eq!(app.shell.sidebar, SidebarPresence::Hidden);
    });
    for (label, tab) in [
        ("Settings…", SettingsTab::General),
        ("Remote…", SettingsTab::Remote),
    ] {
        choose("sidebar.tree", label, &menu, cx);
        app.read_with(cx, |app, _| {
            assert_eq!(app.route(), &Route::Settings { tab })
        });
    }
}

#[gpui::test]
async fn the_menu_of_a_folder_names_it_adds_one_and_removes_it(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, _, cx) = open(cx).await;
    choose("sidebar.folder.folder-1", "Rename", &menu, cx);
    cx.simulate_input("Games");
    cx.simulate_keystrokes("enter");
    assert_eq!(folder_names(&app, cx), ["Games"]);
    choose("sidebar.folder.folder-1", "New folder", &menu, cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(folder_names(&app, cx), ["New folder", "Games"]);
    choose("sidebar.folder.folder-1", "Remove folder", &menu, cx);
    assert_eq!(folder_names(&app, cx), ["New folder"]);
}

#[gpui::test]
async fn a_row_moves_to_a_folder_to_a_new_one_and_out_again(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, _, cx) = open(cx).await;
    let row = "sidebar.row.github.com/acme/other";
    let folder_of = |cx: &VisualTestContext| {
        let tree = tree_of(&app, cx);
        tree.folder_of(OTHER).map(|folder| folder.name.clone())
    };
    for (label, expected) in [
        (OLD_FOLDER, Some(OLD_FOLDER)),
        ("New folder…", Some("New folder")),
        ("Library", None),
    ] {
        right_click(row, cx);
        menu.opened().await;
        menu.pick(label, cx);
        assert_eq!(folder_of(cx).as_deref(), expected, "{label}");
    }
    assert_eq!(
        tree_of(&app, cx)
            .folder_of(APP)
            .map(|folder| folder.id.as_str()),
        Some(FOLDER)
    );
}

#[gpui::test]
async fn an_item_runs_on_the_version_of_its_own_row(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (core, _, cx) = open_with_core(cx).await;
    core.route(
        Method::Get,
        GAME_DETAIL,
        json!({
            "namespace": GAME, "name": "Game", "description": "", "state": "running",
            "user_installed": true, "methods": []
        }),
    );
    right_click("sidebar.row.github.com/acme/game@stable", cx);
    menu.opened().await;
    menu.pick("Stop", cx);
    core.wait_call(Method::Post, STOP_GAME).await;
    assert_eq!(core.calls_to(Method::Post, STOP_GAME), 1);
}

#[gpui::test]
async fn settings_and_inspect_open_right_away_from_a_row(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (core, sidebar, cx) = open_with_core(cx).await;
    serve(&core, GAME, json!({}));
    let app = sidebar.read_with(cx, |sidebar, _| sidebar.app.clone());
    for (label, dialog) in [
        ("Settings…", ArrowDialog::Settings),
        ("Inspect…", ArrowDialog::Inspect),
    ] {
        app.update(cx, |app, cx| app.navigate(Route::Home, cx));
        right_click("sidebar.row.github.com/acme/game@stable", cx);
        menu.opened().await;
        menu.pick(label, cx);
        app.update(cx, |app, _| {
            assert_eq!(app.route(), &Route::arrow(GAME));
            assert_eq!(app.take_dialog(GAME), Some(dialog));
        });
    }
}

#[gpui::test]
async fn a_row_is_marked_at_the_press_while_its_menu_is_still_read(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (core, sidebar, cx) = open_with_core(cx).await;
    let answers = Arc::new(Notify::new());
    let held = answers.clone();
    core.route_fn(Method::Get, GAME_DETAIL, move |_| {
        let held = held.clone();
        async move {
            held.notified().await;
            Err(ApiError::new("gone", 404))
        }
    });
    right_click("sidebar.row.github.com/acme/game@stable", cx);
    assert!(sidebar.read_with(cx, |sidebar, _| sidebar.has_menu_open()));
    assert_eq!(menu.labels(), Vec::<String>::new());
    answers.notify_one();
    menu.opened().await;
    assert_eq!(menu.labels()[..2], ["Stop", "Restart"]);
    menu.pick("New folder", cx);
    assert!(!sidebar.read_with(cx, |sidebar, _| sidebar.has_menu_open()));
}

fn go_to_another_host(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.read_with(cx, |app, _| {
        app.services.library.enter(ANOTHER_HOST);
        app.crossing.update(|crossing| {
            crossing.moved_to(ANOTHER_HOST);
        });
    });
    cx.run_until_parked();
}

#[gpui::test]
async fn a_menu_of_one_host_changes_nothing_on_another(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, _, cx) = open(cx).await;
    right_click("sidebar.folder.folder-1", cx);
    go_to_another_host(&app, cx);
    let mut refusals = Refusals::of(&app, cx);
    menu.pick("New folder", cx);
    assert_eq!(folder_names(&app, cx), Vec::<String>::new());
    let reason = "Another host is in use.";
    refusals
        .is_told_alone("Library couldn't be saved", reason)
        .await;
}

#[gpui::test]
async fn what_is_about_the_sidebar_works_after_the_host_changed(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, _, cx) = open(cx).await;
    right_click("sidebar.tree", cx);
    go_to_another_host(&app, cx);
    menu.pick("Hide Sidebar", cx);
    let shell = app.read_with(cx, |app, _| app.shell);
    assert_eq!(shell.sidebar, SidebarPresence::Hidden);
}

#[gpui::test]
async fn the_menu_key_opens_the_menu_of_an_arrow_too(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    cx.update(crate::menu::install);
    let (core, sidebar, cx) = open_with_core(cx).await;
    core.route_error(Method::Get, GAME_DETAIL, 404, "gone");
    for _ in 0..PRESSES_TO_THE_FIRST_ROW {
        tap("tab", cx);
    }
    tap("menu", cx);
    let subject = sidebar.read_with(cx, |sidebar, _| sidebar.menu_open_on.clone());
    assert_eq!(subject, Some(MenuSubject::Arrow(GAME.into())));
    menu.opened().await;
    let row = cx.debug_bounds("sidebar.row.github.com/acme/game@stable");
    assert_eq!(menu.place(), under(row));
    assert_eq!(menu.labels()[..2], ["Stop", "Restart"]);
}

#[gpui::test]
async fn the_menu_of_the_focused_row_opens_with_the_keyboard(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, sidebar, cx) = open(cx).await;
    cx.update(|window, cx| {
        sidebar.update(cx, |sidebar, cx| sidebar.name_folder(FOLDER, window, cx));
    });
    cx.run_until_parked();
    tap("enter", cx);
    right_click("sidebar.folder.folder-1", cx);
    assert_eq!(menu.place(), MenuPlace::AtPointer);
    let row = cx.debug_bounds("sidebar.folder.folder-1").unwrap();
    for keys in ["shift-f10", "menu"] {
        tap(keys, cx);
        assert_eq!(menu.place(), under(Some(row)));
        assert_eq!(menu.labels(), ["Rename", "New folder", "Remove folder"]);
    }
    menu.pick("Remove folder", cx);
    assert_eq!(folder_names(&app, cx), Vec::<String>::new());
}
