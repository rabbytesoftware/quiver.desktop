use gpui::{
    point, px, size, Entity, Modifiers, MouseDownEvent, MouseUpEvent, ScrollDelta,
    ScrollWheelEvent, TestAppContext, VisualTestContext,
};
use quiver_state::domain::ConnectionStatus;
use quiver_state::library::placement::{Dragged, Landing};
use quiver_state::library::tree::LibraryTree;

use super::super::testing::{
    folder_names, open, press, record, tree_of, APP, FOLDER, OLD_FOLDER, THEME,
};
use crate::model::{AppModel, Route};
use crate::shell::testing::tap;
use crate::views::sidebar::Sidebar;

#[gpui::test]
async fn a_row_opens_the_page_of_its_arrow(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx).await;
    press("sidebar.row.github.com/acme/dark", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::arrow(THEME)));
}

#[gpui::test]
async fn the_caret_folds_the_extensions_and_opens_no_page(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx).await;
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
async fn a_folder_closes_over_its_rows_and_the_rows_below_move_up(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx).await;
    let other = "sidebar.row.github.com/acme/other";
    let before = cx.debug_bounds(other).unwrap().top();
    press("sidebar.folder.folder-1", cx);
    let after = cx.debug_bounds(other).unwrap().top();
    assert_eq!(f32::from(before - after), 80.0);
}

#[gpui::test]
async fn a_second_click_names_a_folder_with_its_old_name_selected(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx).await;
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
async fn escape_and_leaving_the_field_keep_the_typed_name(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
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
async fn a_new_folder_is_named_at_once_and_can_be_removed_there(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    cx.update(|window, cx| sidebar.update(cx, |sidebar, cx| sidebar.add_folder(window, cx)));
    cx.run_until_parked();
    assert_eq!(folder_names(&app, cx), ["New folder", OLD_FOLDER]);
    press("sidebar.folder.remove", cx);
    assert_eq!(folder_names(&app, cx), [OLD_FOLDER]);
}

fn with_rows(
    app: &Entity<AppModel>,
    namespaces: &[String],
    cx: &mut VisualTestContext,
) {
    app.read_with(cx, |app, _| {
        let services = &app.services;
        let records: Vec<_> = namespaces.iter().map(|name| record(name, name)).collect();
        services.arrows.set_catalog(&records);
        services
            .library
            .edit(|tree| add_at_the_end(tree, namespaces));
    });
    cx.run_until_parked();
}

fn add_at_the_end(
    tree: &mut LibraryTree,
    namespaces: &[String],
) {
    for name in namespaces {
        tree.drop_at(&Dragged::Arrow(name.clone()), &Landing::End);
    }
}

#[gpui::test]
async fn each_version_of_an_arrow_opens_and_marks_its_own_row(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    let versions = ["stable", "beta"].map(|name| format!("github.com/acme/game@{name}"));
    with_rows(&app, &versions, cx);
    for (row, version) in [
        ("sidebar.row.github.com/acme/game@beta", &versions[1]),
        ("sidebar.row.github.com/acme/game@stable", &versions[0]),
    ] {
        press(row, cx);
        app.read_with(cx, |app, _| {
            assert_eq!(app.route(), &Route::arrow(version));
        });
        sidebar.read_with(cx, |sidebar, _| {
            assert_eq!(sidebar.library.open_arrow.as_ref(), Some(version));
        });
    }
}

#[gpui::test]
async fn the_page_a_card_opened_without_a_version_marks_one_row(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    with_rows(&app, &["github.com/acme/game@stable".into()], cx);
    app.update(cx, |app, cx| {
        app.navigate(Route::arrow("github.com/acme/game"), cx);
    });
    cx.run_until_parked();
    sidebar.read_with(cx, |sidebar, _| {
        let open = sidebar.library.open_arrow.as_deref();
        assert_eq!(open, Some("github.com/acme/game@stable"));
    });
}

#[gpui::test]
async fn the_keyboard_reaches_every_row_of_a_long_library(cx: &mut TestAppContext) {
    const ROWS: usize = 60;
    let (app, sidebar, cx) = open(cx).await;
    cx.simulate_resize(size(px(300.0), px(500.0)));
    let names: Vec<String> = (0..ROWS)
        .map(|row| format!("github.com/long/{row}"))
        .collect();
    with_rows(&app, &names, cx);
    cx.update(|window, cx| {
        sidebar.update(cx, |sidebar, cx| sidebar.name_folder(FOLDER, window, cx));
    });
    cx.run_until_parked();
    tap("enter", cx);
    assert!(
        is_open(&app, cx),
        "the Enter that ends a name folds nothing"
    );
    for _ in 0..ROWS {
        tap("tab", cx);
    }
    tap("enter", cx);
    let last = Route::arrow(&names[ROWS - 1]);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &last));
}

#[gpui::test]
async fn a_row_that_is_gone_leaves_the_keyboard_to_the_list(cx: &mut TestAppContext) {
    cx.update(crate::menu::install);
    let (app, sidebar, cx) = open(cx).await;
    let names = ["first", "second", "third"].map(|name| format!("github.com/acme/{name}"));
    with_rows(&app, &names, cx);
    cx.update(|window, cx| {
        sidebar.update(cx, |sidebar, cx| sidebar.name_folder(FOLDER, window, cx));
    });
    cx.run_until_parked();
    tap("enter", cx);
    tap("tab", cx);
    tap("tab", cx);
    let left = [names[0].clone(), names[2].clone()];
    with_rows(&app, &left, cx);
    tap("enter", cx);
    tap("enter", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::Home));
    tap("tab", cx);
    tap("tab", cx);
    tap("enter", cx);
    let first = Route::arrow(&names[0]);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &first));
}

fn scroll(
    by: f32,
    sidebar: &Entity<Sidebar>,
    cx: &mut VisualTestContext,
) {
    let offset = |cx: &VisualTestContext| {
        sidebar.read_with(cx, |sidebar, _| sidebar.library.scroll.offset().y)
    };
    let before = offset(cx);
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(100.0), px(300.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(by))),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
    assert_eq!(f32::from(offset(cx) - before), by);
}

#[gpui::test]
async fn a_row_that_is_scrolled_out_of_view_keeps_its_place_in_the_order(cx: &mut TestAppContext) {
    const ROWS: usize = 200;
    const AWAY: f32 = 4000.0;
    cx.update(crate::menu::install);
    let names: Vec<String> = (0..ROWS)
        .map(|row| format!("github.com/long/{row}"))
        .collect();
    for (row, by) in [(1, -AWAY), (ROWS - 2, AWAY)] {
        for (keys, reached) in [("", row), ("tab", row + 1), ("shift-tab", row - 1)] {
            let (app, sidebar, cx) = open(cx).await;
            cx.simulate_resize(size(px(300.0), px(500.0)));
            with_rows(&app, &names, cx);
            cx.update(|window, cx| {
                sidebar.update(cx, |sidebar, cx| sidebar.name_folder(FOLDER, window, cx));
            });
            cx.run_until_parked();
            tap("enter", cx);
            (0..=row).for_each(|_| tap("tab", cx));
            let had_it = cx.update(|window, cx| window.focused(cx));
            scroll(by, &sidebar, cx);
            assert_eq!(cx.update(|window, cx| window.focused(cx)), had_it);
            keys.split_whitespace().for_each(|key| tap(key, cx));
            tap("enter", cx);
            let page = Route::arrow(&names[reached]);
            app.read_with(cx, |app, _| assert_eq!(app.route(), &page, "{by} {keys}"));
        }
    }
}

#[gpui::test]
async fn tab_goes_into_the_tree_at_its_first_and_its_last_row_from_far_away(
    cx: &mut TestAppContext
) {
    const ROWS: usize = 200;
    const AWAY: f32 = 4000.0;
    cx.update(crate::menu::install);
    let names: Vec<String> = (0..ROWS)
        .map(|row| format!("github.com/long/{row}"))
        .collect();
    let (app, sidebar, cx) = open(cx).await;
    cx.simulate_resize(size(px(300.0), px(500.0)));
    with_rows(&app, &names, cx);
    cx.update(|window, cx| {
        sidebar.update(cx, |sidebar, cx| sidebar.name_folder(FOLDER, window, cx));
    });
    cx.run_until_parked();
    tap("enter", cx);
    tap("shift-tab", cx);
    scroll(-AWAY, &sidebar, cx);
    let was_open = is_open(&app, cx);
    tap("tab", cx);
    tap("enter", cx);
    assert_ne!(is_open(&app, cx), was_open, "the folder is the first row");
    (0..=ROWS).for_each(|_| tap("tab", cx));
    scroll(AWAY, &sidebar, cx);
    tap("shift-tab", cx);
    tap("enter", cx);
    let last = Route::arrow(&names[ROWS - 1]);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &last));
}

#[gpui::test]
async fn retry_keeps_the_keyboard_while_the_tree_is_scrolled(cx: &mut TestAppContext) {
    const ROWS: usize = 200;
    cx.update(crate::menu::install);
    let names: Vec<String> = (0..ROWS)
        .map(|row| format!("github.com/long/{row}"))
        .collect();
    let (app, sidebar, cx) = open(cx).await;
    cx.simulate_resize(size(px(300.0), px(500.0)));
    with_rows(&app, &names, cx);
    app.read_with(cx, |app, _| {
        let status = &app.services.status;
        status.set_status(ConnectionStatus::Disconnected);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        sidebar.update(cx, |sidebar, cx| sidebar.name_folder(FOLDER, window, cx));
    });
    cx.run_until_parked();
    tap("enter", cx);
    tap("shift-tab", cx);
    let retry = cx.update(|window, cx| window.focused(cx));
    let is_told = sidebar.read_with(cx, |sidebar, _| sidebar.library.list.is_unreachable);
    assert!(is_told && cx.debug_bounds("sidebar.notice.retry").is_some());
    scroll(-4000.0, &sidebar, cx);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), retry);
    let was_open = is_open(&app, cx);
    tap("tab", cx);
    tap("enter", cx);
    assert_ne!(is_open(&app, cx), was_open, "the folder is the next row");
}

fn is_open(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> bool {
    tree_of(app, cx).folders().all(|folder| folder.open)
}
