mod page;
mod rows;

use gpui::{
    AppContext, Entity, Focusable, KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext,
    VisualTestContext,
};
use quiver_ui::{focus_next, focus_previous, InputState};

use self::page::Page;
use self::rows::{Rows, LIST_CLOSED};
use crate::{open, tap};

const ALL: [&str; 4] = ["add", "first", "second", "last"];

#[gpui::test]
fn the_keyboard_goes_back_to_where_it_was_when_the_modal_opened(cx: &mut TestAppContext) {
    for has_sheet in [false, true] {
        let (page, cx) = open(cx, move |window, cx| Page {
            fields: [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx))),
            has_sheet,
            is_open: false,
        });
        let turn = |is_open: bool, cx: &mut VisualTestContext| {
            page.update(cx, |page, cx| {
                page.is_open = is_open;
                cx.notify();
            });
            cx.run_until_parked();
        };
        let below = page.read_with(cx, |page, cx| page.fields[0].focus_handle(cx));
        cx.update(|window, _| window.focus(&below));
        cx.simulate_input("ab");
        turn(true, cx);
        assert!(!cx.update(|window, _| below.is_focused(window)));
        turn(false, cx);
        cx.simulate_input("cd");
        let typed = page.read_with(cx, |page, cx| page.fields[0].read(cx).value().to_string());
        assert_eq!(typed, "abcd", "a sheet: {has_sheet}");
    }
}

#[gpui::test]
fn a_field_that_got_the_keyboard_as_the_modal_closed_keeps_it(cx: &mut TestAppContext) {
    for has_sheet in [false, true] {
        let (page, cx) = open(cx, move |window, cx| Page {
            fields: [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx))),
            has_sheet,
            is_open: true,
        });
        cx.run_until_parked();
        let below = page.read_with(cx, |page, cx| page.fields[0].focus_handle(cx));
        assert!(!cx.update(|window, _| below.is_focused(window)));
        page.update_in(cx, |page, window, cx| {
            page.is_open = false;
            window.focus(&below);
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_input("ab");
        let typed = page.read_with(cx, |page, cx| page.fields[0].read(cx).value().to_string());
        assert_eq!(typed, "ab", "a sheet: {has_sheet}");
    }
}

fn asked_by_keyboard(
    opener: usize,
    are_in_a_dialog: bool,
    cx: &mut TestAppContext,
) -> (Entity<Rows>, &mut VisualTestContext) {
    let (rows, cx) = open(cx, move |_, _| Rows {
        shown: ALL.to_vec(),
        disabled: None,
        asked: None,
        pressed: Vec::new(),
        are_in_a_dialog,
    });
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    (0..=opener).for_each(|_| cx.update(focus_next));
    tap(cx, "enter");
    cx.run_until_parked();
    assert_eq!(rows.read_with(cx, |rows, _| rows.asked), Some(ALL[opener]));
    (rows, cx)
}

fn change(
    rows: &Entity<Rows>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut Rows),
) {
    rows.update(cx, |rows, cx| {
        change(rows);
        cx.notify();
    });
    cx.run_until_parked();
}

fn pressed_after(
    rows: &Entity<Rows>,
    cx: &mut VisualTestContext,
    key: &str,
) -> Vec<&'static str> {
    change(rows, cx, |rows| rows.pressed.clear());
    tap(cx, key);
    change(rows, cx, |rows| rows.asked = None);
    rows.read_with(cx, |rows, _| rows.pressed.clone())
}

fn leave_only(
    left: &[&'static str],
    goes_first: bool,
    rows: &Entity<Rows>,
    cx: &mut VisualTestContext,
) {
    let goes = |rows: &mut Rows| rows.shown = left.to_vec();
    if goes_first {
        change(rows, cx, goes);
    }
    change(rows, cx, |rows| rows.asked = None);
    change(rows, cx, goes);
}

fn step(
    key: &str,
    are_in_a_dialog: bool,
    cx: &mut VisualTestContext,
) {
    match (are_in_a_dialog, key) {
        (true, _) => tap(cx, key),
        (false, "tab") => cx.update(focus_next),
        (false, _) => cx.update(focus_previous),
    }
}

#[gpui::test]
fn what_is_gone_keeps_the_keyboard_until_tab_leads_to_what_is_beside_it(cx: &mut TestAppContext) {
    let cases: [(usize, &[&'static str], &str, &str); 4] = [
        (2, &["add", "first", "last"], "last", "first"),
        (3, &["add", "first", "second"], "add", "second"),
        (1, &["add", "other", "last"], "other", "add"),
        (0, &["first", "second", "last"], "first", "last"),
    ];
    let ways = [(false, true), (false, false), (true, true), (true, false)];
    for ((opener, left, next, previous), (are_in_a_dialog, goes_first)) in cases
        .into_iter()
        .flat_map(|case| ways.map(|way| (case, way)))
    {
        for (key, expected) in [("tab", next), ("shift-tab", previous)] {
            let (rows, cx) = asked_by_keyboard(opener, are_in_a_dialog, cx);
            leave_only(left, goes_first, &rows, cx);
            assert_eq!(pressed_after(&rows, cx, "enter"), [""; 0]);
            assert_eq!(pressed_after(&rows, cx, "space"), [""; 0]);
            step(key, are_in_a_dialog, cx);
            let case = format!("{key} {opener} {are_in_a_dialog} {goes_first}");
            assert_eq!(pressed_after(&rows, cx, "enter"), [expected], "{case}");
        }
    }
}

#[gpui::test]
fn a_dialog_still_hears_escape_after_the_control_with_the_keyboard_is_gone(
    cx: &mut TestAppContext
) {
    let (rows, cx) = asked_by_keyboard(2, true, cx);
    leave_only(&["add"], false, &rows, cx);
    assert_eq!(pressed_after(&rows, cx, "escape"), [LIST_CLOSED]);
}

#[gpui::test]
fn a_page_that_has_changed_whole_is_entered_at_its_first_control(cx: &mut TestAppContext) {
    let (rows, cx) = asked_by_keyboard(1, false, cx);
    leave_only(&[], false, &rows, cx);
    change(&rows, cx, |rows| rows.shown = vec!["new", "newer"]);
    assert_eq!(pressed_after(&rows, cx, "enter"), [""; 0]);
    cx.update(focus_next);
    assert_eq!(pressed_after(&rows, cx, "enter"), ["new"]);
}

#[gpui::test]
fn a_control_keeps_the_keyboard_while_it_is_disabled(cx: &mut TestAppContext) {
    let (rows, cx) = asked_by_keyboard(1, false, cx);
    change(&rows, cx, |rows| rows.disabled = Some(ALL[1]));
    change(&rows, cx, |rows| rows.asked = None);
    assert_eq!(pressed_after(&rows, cx, "enter"), [""; 0]);
    change(&rows, cx, |rows| rows.disabled = None);
    assert_eq!(pressed_after(&rows, cx, "enter"), [ALL[1]]);
}

#[gpui::test]
fn the_release_of_the_key_that_closed_a_dialog_presses_nothing(cx: &mut TestAppContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    let (rows, cx) = asked_by_keyboard(1, false, cx);
    change(&rows, cx, |rows| rows.pressed.clear());
    cx.simulate_keystrokes("enter");
    change(&rows, cx, |rows| rows.asked = None);
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: true,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    assert_eq!(rows.read_with(cx, |rows, _| rows.pressed.clone()), [""; 0]);
    assert_eq!(pressed_after(&rows, cx, "enter"), [ALL[1]]);
}
