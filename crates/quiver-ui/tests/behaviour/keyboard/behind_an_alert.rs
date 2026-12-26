mod held_alert;
mod rows;

use gpui::{Entity, KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};
use quiver_ui::{install_alert, AlertAnswer};

use self::held_alert::HeldAlert;
use self::rows::Rows;
use crate::{open, tap};

fn asked(cx: &mut TestAppContext) -> (Entity<Rows>, HeldAlert, &mut VisualTestContext) {
    let alert = HeldAlert::default();
    let (rows, cx) = open(cx, |_, _| Rows {
        shown: vec!["one", "two"],
        pressed: Vec::new(),
    });
    cx.update(|window, cx| {
        install_alert(cx, alert.clone());
        window.activate_window();
        window.focus_next();
        window.focus_next();
    });
    cx.run_until_parked();
    tap(cx, "enter");
    cx.run_until_parked();
    assert_eq!(alert.count(), 1);
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
    (rows, alert, cx)
}

fn pressed_with(
    rows: &Entity<Rows>,
    keys: &[&str],
    cx: &mut VisualTestContext,
) -> Vec<&'static str> {
    rows.update(cx, |rows, _| rows.pressed.clear());
    for key in keys {
        tap(cx, key);
        cx.run_until_parked();
    }
    rows.read_with(cx, |rows, _| rows.pressed.clone())
}

#[gpui::test]
fn the_control_that_asked_has_the_keyboard_again(cx: &mut TestAppContext) {
    let (rows, alert, cx) = asked(cx);
    alert.answer(AlertAnswer::Cancel, cx);
    assert_eq!(pressed_with(&rows, &["enter"], cx), ["one"]);
}

#[gpui::test]
fn a_control_that_goes_with_the_answer_or_before_it_leaves_its_place(cx: &mut TestAppContext) {
    for answer in [AlertAnswer::Go, AlertAnswer::Cancel] {
        let (rows, alert, cx) = asked(cx);
        if answer == AlertAnswer::Cancel {
            rows.update(cx, |rows, cx| {
                rows.shown = vec!["two"];
                cx.notify();
            });
            cx.run_until_parked();
        }
        alert.answer(answer, cx);
        assert_eq!(pressed_with(&rows, &["enter"], cx), [""; 0], "{answer:?}");
        assert_eq!(pressed_with(&rows, &["tab", "enter"], cx), ["two"]);
    }
}

#[gpui::test]
fn the_enter_that_answered_does_not_ask_again(cx: &mut TestAppContext) {
    let (rows, alert, cx) = asked(cx);
    let keystroke = Keystroke::parse("enter").unwrap();
    alert.answer(AlertAnswer::Cancel, cx);
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: true,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
    assert_eq!(alert.count(), 0);
    assert_eq!(pressed_with(&rows, &["enter"], cx), ["one"]);
    assert_eq!(alert.count(), 1);
}
