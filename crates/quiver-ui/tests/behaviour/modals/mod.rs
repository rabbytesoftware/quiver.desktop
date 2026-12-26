mod behind;
mod dialog_title;
mod empty;
mod host;
mod popover_in_a_dialog;

use gpui::{point, px, Modifiers, TestAppContext, VisualTestContext};

use crate::{centre, open, tap};
use behind::Behind;
use empty::Empty;
use host::Host;

const HOSTS: [fn() -> Host; 2] = [Host::with_dialog, Host::with_sheet];
const INSIDE: [&str; 2] = ["first", "second"];

fn assert_closes(
    cx: &mut TestAppContext,
    dismiss: fn(&mut VisualTestContext),
) {
    for host in HOSTS {
        let (host, cx) = open(cx, move |_, _| host());
        cx.run_until_parked();
        let inside = centre(cx, "modal");
        cx.simulate_click(inside, Modifiers::none());
        assert!(host.read_with(cx, |host, _| host.is_open), "a press inside");
        dismiss(cx);
        assert!(!host.read_with(cx, |host, _| host.is_open));
    }
}

#[gpui::test]
fn the_close_button_closes(cx: &mut TestAppContext) {
    assert_closes(cx, |cx| {
        let close = centre(cx, "modal-close");
        cx.simulate_click(close, Modifiers::none());
    });
}

#[gpui::test]
fn escape_closes(cx: &mut TestAppContext) {
    assert_closes(cx, |cx| cx.simulate_keystrokes("escape"));
}

#[gpui::test]
fn a_press_beside_it_closes(cx: &mut TestAppContext) {
    assert_closes(cx, |cx| {
        cx.simulate_click(point(px(4.), px(4.)), Modifiers::none());
    });
}

#[gpui::test]
fn tab_reaches_what_is_in_a_dialog_and_nothing_behind_it(cx: &mut TestAppContext) {
    for (key, expected) in [
        ("tab", ["first", "second", "first"]),
        ("shift-tab", ["second", "first", "second"]),
    ] {
        let (view, cx) = open(cx, |_, _| Behind::default());
        cx.run_until_parked();
        for _ in expected {
            tap(cx, key);
            tap(cx, "enter");
        }
        let pressed = view.read_with(cx, |view, _| view.pressed.clone());
        assert_eq!(pressed, expected, "{key}");
    }
}

#[gpui::test]
fn tab_stays_where_it_is_in_a_dialog_without_controls(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Empty);
    cx.run_until_parked();
    let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| window.focused(cx));
    let before = focused(cx);
    assert!(before.is_some());
    tap(cx, "tab");
    assert_eq!(focused(cx), before);
}
