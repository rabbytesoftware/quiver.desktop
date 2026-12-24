mod page;
mod rows;

use gpui::{AppContext, Entity, Focusable, TestAppContext, VisualTestContext};
use quiver_ui::InputState;

use self::page::Page;
use self::rows::Rows;
use crate::{open, tap};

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

fn opened<'a>(
    shown: &[&'static str],
    cx: &'a mut TestAppContext,
) -> (Entity<Rows>, &'a mut VisualTestContext) {
    let shown = shown.to_vec();
    let (rows, cx) = open(cx, move |_, _| Rows {
        shown,
        asked: None,
        pressed: Vec::new(),
    });
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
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

#[gpui::test]
fn the_keyboard_goes_to_what_stands_where_the_opener_was(cx: &mut TestAppContext) {
    let all = ["add", "first", "second", "last"];
    let cases: [(usize, &[&'static str], &str); 5] = [
        (2, &["add", "first", "last"], "last"),
        (3, &["add", "first", "second"], "second"),
        (1, &["add"], "add"),
        (1, &["add", "other"], "other"),
        (2, &all, "second"),
    ];
    for (opener, left, expected) in cases {
        for goes_before_it_closes in [true, false] {
            let (rows, cx) = opened(&all, cx);
            (0..=opener).for_each(|_| cx.update(|window, _| window.focus_next()));
            tap(cx, "enter");
            assert_eq!(rows.read_with(cx, |rows, _| rows.asked), Some(all[opener]));
            let goes = |rows: &mut Rows| rows.shown = left.to_vec();
            let closes = |rows: &mut Rows| rows.asked = None;
            match goes_before_it_closes {
                true => {
                    change(&rows, cx, goes);
                    change(&rows, cx, closes);
                }
                false => {
                    change(&rows, cx, closes);
                    change(&rows, cx, goes);
                }
            }
            tap(cx, "enter");
            let pressed = rows.read_with(cx, |rows, _| rows.pressed.clone());
            assert_eq!(pressed, [all[opener], expected], "{goes_before_it_closes}");
        }
    }
}
