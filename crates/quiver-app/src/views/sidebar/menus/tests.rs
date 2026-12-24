use gpui::{TestAppContext, VisualTestContext};
use quiver_state::core_api::Method;
use quiver_state::settings::{RemoteControl, SettingsTab};
use quiver_state::shell::{SidebarPresence, SidebarSide};

use crate::model::Route;
use crate::views::menus::testing::{right_click, MenuInHand};
use crate::views::sidebar::testing::{
    folder_names, menu_opened, open, open_with_core, tree_of, APP, FOLDER, OLD_FOLDER, OTHER,
};
use crate::views::starting::testing::STOP_GAME;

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
fn the_menu_of_the_sidebar_hides_it_moves_it_and_goes_to_settings(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, _, cx) = open(cx);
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
fn the_menu_of_a_folder_names_it_adds_one_and_removes_it(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, _, cx) = open(cx);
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
    let (app, sidebar, cx) = open(cx);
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
        menu_opened(&sidebar, cx).await;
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
    let (core, sidebar, cx) = open_with_core(cx);
    right_click("sidebar.row.github.com/acme/game@stable", cx);
    menu_opened(&sidebar, cx).await;
    menu.pick("Stop", cx);
    core.wait_call(Method::Post, STOP_GAME).await;
    assert_eq!(core.calls_to(Method::Post, STOP_GAME), 1);
}
