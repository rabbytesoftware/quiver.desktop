use gpui::{point, px, Modifiers, MouseButton, TestAppContext, VisualTestContext};
use quiver_state::sidebar::DropMark;

use super::hand::{at, carry, is_at_rest, let_go, mark_in};
use crate::views::menus::testing::{right_click, MenuInHand};
use crate::views::sidebar::testing::{open, record, tree_of, APP, FOLDER, OTHER};

const FOLDER_ROW: &str = "sidebar.folder.folder-1";
const OTHER_ROW: &str = "sidebar.row.github.com/acme/other";
const NEW: &str = "github.com/acme/new";
const LAB: &str = "lab";

fn has_drag(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| cx.has_active_drag())
}

#[gpui::test]
async fn escape_and_a_release_outside_the_window_change_nothing(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    let before = tree_of(&app, cx);
    let (from, over) = (at(OTHER_ROW, 0.5, cx), at(FOLDER_ROW, 0.1, cx));
    carry(from, over, cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(is_at_rest(&sidebar, cx));
    let_go(over, cx);
    assert_eq!(tree_of(&app, cx), before);
    let outside = point(px(-40.0), px(-40.0));
    carry(from, over, cx);
    carry(from, outside, cx);
    let_go(outside, cx);
    assert!(is_at_rest(&sidebar, cx));
    assert_eq!(tree_of(&app, cx), before);
}

#[gpui::test]
async fn a_release_nobody_told_of_ends_the_drag_with_the_next_move(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    let before = tree_of(&app, cx);
    let over = at(FOLDER_ROW, 0.1, cx);
    carry(at(OTHER_ROW, 0.5, cx), over, cx);
    cx.simulate_mouse_move(over, None, Modifiers::none());
    cx.run_until_parked();
    assert!(is_at_rest(&sidebar, cx));
    assert_eq!(tree_of(&app, cx), before);
}

#[gpui::test]
async fn the_drag_of_an_arrow_that_vanishes_ends(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    let over = at(FOLDER_ROW, 0.1, cx);
    carry(at(OTHER_ROW, 0.5, cx), over, cx);
    app.read_with(cx, |app, _| {
        app.services.arrows.set_catalog(&[record(APP, "App")]);
    });
    cx.run_until_parked();
    assert!(is_at_rest(&sidebar, cx));
    let before = tree_of(&app, cx);
    let_go(over, cx);
    assert_eq!(tree_of(&app, cx), before);
}

#[gpui::test]
async fn a_row_that_vanishes_under_the_pointer_takes_nothing(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    let over = at("sidebar.row.github.com/acme/app", 0.1, cx);
    carry(at(OTHER_ROW, 0.5, cx), over, cx);
    assert_eq!(mark_in(&sidebar, cx), Some(DropMark::Above(APP.into())));
    app.read_with(cx, |app, _| {
        app.services.library.edit(|tree| tree.remove_folder(FOLDER));
        app.services.library.edit(|tree| tree.remove_arrow(APP));
        app.services.arrows.set_catalog(&[record(OTHER, "Other")]);
    });
    cx.run_until_parked();
    let before = tree_of(&app, cx);
    let_go(over, cx);
    assert_eq!(tree_of(&app, cx).nodes, before.nodes);
    assert!(is_at_rest(&sidebar, cx));
}

#[gpui::test]
async fn a_row_that_is_added_during_the_drag_moves_the_mark_to_what_is_under_the_pointer(
    cx: &mut TestAppContext
) {
    let (app, sidebar, cx) = open(cx).await;
    let over = at(FOLDER_ROW, 0.1, cx);
    carry(at(OTHER_ROW, 0.5, cx), over, cx);
    app.read_with(cx, |app, _| {
        let records = [
            record(APP, "App"),
            record(OTHER, "Other"),
            record(NEW, "New"),
        ];
        app.services.arrows.set_catalog(&records);
        app.services.library.edit(|tree| {
            tree.nodes
                .insert(0, quiver_state::library::tree::TreeNode::arrow(NEW))
        });
    });
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert_eq!(mark_in(&sidebar, cx), Some(DropMark::Above(NEW.into())));
}

#[gpui::test]
async fn a_right_click_ends_the_drag_and_opens_no_menu(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, sidebar, cx) = open(cx).await;
    let before = tree_of(&app, cx);
    let over = at(FOLDER_ROW, 0.1, cx);
    carry(at(OTHER_ROW, 0.5, cx), over, cx);
    cx.simulate_mouse_down(over, MouseButton::Right, Modifiers::none());
    assert!(is_at_rest(&sidebar, cx));
    cx.simulate_mouse_up(over, MouseButton::Right, Modifiers::none());
    let_go(over, cx);
    assert_eq!(tree_of(&app, cx), before);
    assert_eq!(menu.labels(), Vec::<String>::new());
    right_click(FOLDER_ROW, cx);
    assert_eq!(menu.labels(), ["Rename", "New folder", "Remove folder"]);
}

#[gpui::test]
async fn a_right_click_after_a_release_nobody_told_of_opens_its_menu(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (_, sidebar, cx) = open(cx).await;
    let over = at(FOLDER_ROW, 0.1, cx);
    carry(at(OTHER_ROW, 0.5, cx), over, cx);
    cx.simulate_mouse_down(over, MouseButton::Right, Modifiers::none());
    assert!(is_at_rest(&sidebar, cx));
    right_click(FOLDER_ROW, cx);
    assert_eq!(menu.labels(), ["Rename", "New folder", "Remove folder"]);
}

#[gpui::test]
async fn the_drag_ends_when_another_host_is_shown(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    let before = tree_of(&app, cx);
    let over = at(FOLDER_ROW, 0.1, cx);
    carry(at(OTHER_ROW, 0.5, cx), over, cx);
    app.read_with(cx, |app, _| {
        app.crossing.update(|crossing| crossing.moved_to(LAB));
    });
    cx.run_until_parked();
    assert!(!has_drag(cx));
    assert!(is_at_rest(&sidebar, cx));
    let_go(over, cx);
    assert_eq!(tree_of(&app, cx), before);
}
