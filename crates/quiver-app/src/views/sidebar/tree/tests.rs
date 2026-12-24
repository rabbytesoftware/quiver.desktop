use gpui::{Modifiers, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext};

use super::super::testing::{folder_names, open, press, tree_of, APP, FOLDER, OLD_FOLDER, THEME};
use crate::model::Route;

#[gpui::test]
fn a_row_opens_the_page_of_its_arrow(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx);
    press("sidebar.row.github.com/acme/dark", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::arrow(THEME)));
}

#[gpui::test]
fn the_caret_folds_the_extensions_and_opens_no_page(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx);
    let row = "sidebar.row.github.com/acme/app";
    let at = cx.debug_bounds(row).unwrap().center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    let other = "sidebar.row.github.com/acme/other";
    let before = cx.debug_bounds(other).unwrap().top();
    press("sidebar.caret.github.com/acme/app", cx);
    assert!(tree_of(&app, cx).folded.contains(APP));
    let after = cx.debug_bounds(other).unwrap().top();
    assert_eq!(f32::from(before - after), 40.0);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::Home));
}

#[gpui::test]
fn a_folder_closes_over_its_rows_and_the_rows_below_move_up(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx);
    let other = "sidebar.row.github.com/acme/other";
    let before = cx.debug_bounds(other).unwrap().top();
    press("sidebar.folder.folder-1", cx);
    let after = cx.debug_bounds(other).unwrap().top();
    assert_eq!(f32::from(before - after), 80.0);
}

#[gpui::test]
fn a_second_click_names_a_folder_with_its_old_name_selected(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx);
    let at = cx.debug_bounds("sidebar.folder.folder-1").unwrap().center();
    cx.simulate_event(MouseDownEvent {
        position: at,
        click_count: 2,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        position: at,
        click_count: 2,
        ..Default::default()
    });
    cx.run_until_parked();
    cx.simulate_input("Games");
    cx.simulate_keystrokes("enter");
    assert_eq!(folder_names(&app, cx), ["Games"]);
}

#[gpui::test]
fn escape_and_leaving_the_field_keep_the_typed_name(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx);
    let name = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            sidebar.update(cx, |sidebar, cx| sidebar.name_folder(FOLDER, window, cx));
        });
        cx.run_until_parked();
    };
    name(cx);
    cx.simulate_input("One");
    cx.simulate_keystrokes("escape");
    assert_eq!(folder_names(&app, cx), ["One"]);
    name(cx);
    cx.simulate_input("Two");
    cx.update(|window, _| window.blur());
    cx.run_until_parked();
    assert_eq!(folder_names(&app, cx), ["Two"]);
}

#[gpui::test]
fn a_new_folder_is_named_at_once_and_can_be_removed_there(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx);
    cx.update(|window, cx| sidebar.update(cx, |sidebar, cx| sidebar.add_folder(window, cx)));
    cx.run_until_parked();
    assert_eq!(folder_names(&app, cx), ["New folder", OLD_FOLDER]);
    press("sidebar.folder.remove", cx);
    assert_eq!(folder_names(&app, cx), [OLD_FOLDER]);
}
