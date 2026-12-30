mod asking_buttons;
mod questions;

use gpui::{KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext};
use quiver_ui::{install_alert, install_menu};

use self::asking_buttons::AskingButtons;
use self::questions::Questions;
use crate::{centre, open, tap};

fn shown(cx: &mut TestAppContext) -> (Questions, &mut VisualTestContext) {
    let heard = Questions::default();
    let page = AskingButtons(heard.clone());
    let (_, cx) = open(cx, |_, _| page);
    cx.update(|window, cx| {
        install_alert(cx, heard.clone());
        install_menu(cx, heard.clone());
        window.activate_window();
    });
    cx.run_until_parked();
    (heard, cx)
}

fn release_alone(cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
}

#[gpui::test]
fn an_enter_that_answered_the_system_does_not_ask_again(cx: &mut TestAppContext) {
    for (place, asked) in [(2, "question"), (3, "menu"), (4, "menu")] {
        let (heard, cx) = shown(cx);
        (0..place).for_each(|_| cx.update(|window, _| window.focus_next()));
        tap(cx, "enter");
        cx.run_until_parked();
        release_alone(cx);
        assert_eq!(*heard.0.borrow(), [asked], "{place}");
        tap(cx, "enter");
        assert_eq!(*heard.0.borrow(), [asked, asked], "{place}");
    }
}

#[gpui::test]
fn an_enter_that_answered_a_question_of_the_mouse_presses_nothing(cx: &mut TestAppContext) {
    let (heard, cx) = shown(cx);
    cx.update(|window, _| window.focus_next());
    tap(cx, "enter");
    let ask = centre(cx, "ask");
    cx.simulate_click(ask, Modifiers::none());
    cx.run_until_parked();
    release_alone(cx);
    assert_eq!(*heard.0.borrow(), ["other", "question"]);
}

#[gpui::test]
fn a_press_whose_release_went_elsewhere_is_over(cx: &mut TestAppContext) {
    let leaves: [fn(&mut VisualTestContext); 2] = [
        |cx| {
            cx.deactivate_window();
            cx.update(|window, _| window.activate_window());
        },
        |cx| {
            cx.update(|window, _| window.focus_next());
            cx.run_until_parked();
            cx.update(|window, _| window.focus_prev());
        },
    ];
    for (way, leave) in leaves.into_iter().enumerate() {
        let (heard, cx) = shown(cx);
        cx.update(|window, _| window.focus_next());
        cx.simulate_keystrokes("enter");
        leave(cx);
        cx.run_until_parked();
        release_alone(cx);
        assert_eq!(*heard.0.borrow(), [""; 0], "{way}");
        tap(cx, "enter");
        assert_eq!(*heard.0.borrow(), ["other"], "{way}");
    }
}

#[gpui::test]
fn a_release_with_another_key_held_ends_the_press_too(cx: &mut TestAppContext) {
    let (heard, cx) = shown(cx);
    cx.update(|window, _| window.focus_next());
    cx.simulate_keystrokes("enter");
    let keystroke = Keystroke::parse("shift-enter").unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
    release_alone(cx);
    assert_eq!(*heard.0.borrow(), [""; 0]);
}
