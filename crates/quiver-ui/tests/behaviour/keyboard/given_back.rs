mod opener;
mod page;

use gpui::{
    AppContext, Entity, Focusable, KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext,
    VisualTestContext,
};
use quiver_ui::InputState;

use self::opener::Opener;
use self::page::Page;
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

fn asked_by_keyboard(cx: &mut TestAppContext) -> (Entity<Opener>, &mut VisualTestContext) {
    let (opener, cx) = open(cx, |_, _| Opener::default());
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.update(|window, _| window.focus_next());
    tap(cx, "enter");
    cx.run_until_parked();
    assert!(opener.read_with(cx, |opener, _| opener.is_asked));
    (opener, cx)
}

#[gpui::test]
fn the_release_of_the_key_that_closed_a_dialog_presses_nothing(cx: &mut TestAppContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    let (opener, cx) = asked_by_keyboard(cx);
    cx.simulate_keystrokes("enter");
    opener.update(cx, |opener, cx| {
        opener.is_asked = false;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: true,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    assert_eq!(opener.read_with(cx, |opener, _| opener.presses), 1);
    tap(cx, "enter");
    assert_eq!(opener.read_with(cx, |opener, _| opener.presses), 2);
}

#[gpui::test]
fn an_enter_that_only_came_up_behind_a_closed_dialog_presses_nothing(cx: &mut TestAppContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    let (opener, cx) = asked_by_keyboard(cx);
    opener.update(cx, |opener, cx| {
        opener.is_asked = false;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_event(KeyUpEvent { keystroke });
    assert_eq!(opener.read_with(cx, |opener, _| opener.presses), 1);
}
