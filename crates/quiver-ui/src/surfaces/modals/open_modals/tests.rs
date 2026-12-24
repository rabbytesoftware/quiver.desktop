mod asking;
mod first_line;
mod lower;

use std::cell::RefCell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{Entity, TestAppContext, VisualTestContext, WindowOptions};
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};

use self::asking::Asking;
use self::first_line::FirstLine;
use self::lower::Lower;
use super::*;
use crate::surfaces::alerts::open_alert::OpenAlert;
use crate::surfaces::alerts::open_alerts::{end_alert, keep_alert};
use crate::{install_menu, InputState};

const PAGE: usize = 0;
const LOWER: [usize; 2] = [1, 2];
const UPPER: usize = 3;

fn install(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        crate::install(cx, Mode::Light, Backing::Opaque, &tokens);
    });
}

fn asking(cx: &mut TestAppContext) -> (Entity<Asking>, &mut VisualTestContext) {
    let slot = Rc::new(RefCell::new(None));
    let built = slot.clone();
    let window = cx.update(|cx| {
        let root = move |window: &mut Window, cx: &mut App| {
            let fields = [(); 4].map(|()| Some(cx.new(|cx| InputState::new(window, cx))));
            let on_the_page = fields[PAGE].clone().unwrap();
            on_the_page.update(cx, |field, cx| field.focus(window, cx));
            let asking = cx.new(|_| Asking {
                fields,
                lower: Lower::Closed,
                begins_at: None,
                is_upper_open: false,
                heard: Vec::new(),
            });
            built.replace(Some(asking.clone()));
            crate::window_root(asking, window, cx)
        };
        cx.open_window(WindowOptions::default(), root).unwrap()
    });
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    let asking = slot.take().unwrap();
    cx.run_until_parked();
    (asking, cx)
}

fn change(
    asking: &Entity<Asking>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut Asking),
) {
    asking.update(cx, |asking, cx| {
        change(asking);
        cx.notify();
    });
    settle(cx);
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|_, _| ());
    cx.run_until_parked();
}

fn typed(
    asking: &Entity<Asking>,
    cx: &VisualTestContext,
) -> [String; 4] {
    asking.read_with(cx, |asking, cx| {
        let fields = asking.fields.each_ref();
        fields.map(|field| match field {
            Some(field) => field.read(cx).value().to_string(),
            None => String::new(),
        })
    })
}

fn heard(
    asking: &Entity<Asking>,
    cx: &mut VisualTestContext,
) -> Vec<&'static str> {
    asking.update(cx, |asking, _| std::mem::take(&mut asking.heard))
}

#[gpui::test]
fn only_the_top_one_has_the_keyboard_and_the_one_below_gets_it_back_where_it_was(
    cx: &mut TestAppContext
) {
    install(cx);
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    cx.simulate_keystrokes("tab");
    cx.simulate_input("ab");
    change(&asking, cx, |asking| asking.is_upper_open = true);
    cx.simulate_input("cd");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("ef");
    assert_eq!(typed(&asking, cx), ["", "", "ab", "cdef"]);

    change(&asking, cx, |asking| asking.is_upper_open = false);
    cx.simulate_input("gh");
    assert_eq!(typed(&asking, cx), ["", "", "abgh", "cdef"]);
}

#[gpui::test]
fn a_covered_dialog_whose_field_vanished_begins_at_its_first_one(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    change(&asking, cx, |asking| asking.is_upper_open = true);
    let kept = asking.read_with(cx, |asking, _| asking.fields[LOWER[0]].clone());
    change(&asking, cx, |asking| asking.fields[LOWER[0]] = None);
    change(&asking, cx, |asking| asking.is_upper_open = false);
    cx.simulate_input("ab");
    assert_eq!(typed(&asking, cx), ["", "", "ab", ""]);
    drop(kept);
}

#[gpui::test]
fn only_the_top_one_hears_escape_and_not_the_page_behind(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| {
        asking.lower = Lower::Open;
        asking.is_upper_open = true;
    });
    cx.simulate_keystrokes("escape");
    change(&asking, cx, |asking| asking.is_upper_open = false);
    cx.simulate_keystrokes("escape");
    change(&asking, cx, |asking| asking.lower = Lower::Closed);
    cx.simulate_keystrokes("escape");
    assert_eq!(heard(&asking, cx), ["upper", "lower", "page"]);
}

#[gpui::test]
fn the_first_field_of_each_step_has_the_keyboard(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    cx.simulate_input("ab");
    assert_eq!(typed(&asking, cx), ["", "ab", "", ""]);
    change(&asking, cx, |asking| asking.fields[LOWER[0]] = None);
    cx.simulate_input("cd");
    assert_eq!(typed(&asking, cx), ["", "", "cd", ""]);
}

#[gpui::test]
fn the_keyboard_goes_back_to_the_page_when_the_last_one_goes(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    for goes in [Lower::Closed, Lower::NotDrawn] {
        change(&asking, cx, |asking| asking.lower = Lower::Open);
        change(&asking, cx, |asking| asking.is_upper_open = true);
        change(&asking, cx, |asking| {
            asking.is_upper_open = false;
            asking.lower = goes;
        });
        cx.simulate_input("a");
    }
    assert_eq!(typed(&asking, cx), ["aa", "", "", ""]);
    let windows = cx.update(|_, cx| cx.global::<OpenModals>().windows.len());
    assert_eq!(windows, 0);
}

#[gpui::test]
fn nothing_has_the_keyboard_when_what_had_it_on_the_page_has_gone(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    let had_it = cx.update(|window, cx| {
        let had_it = cx.focus_handle();
        window.focus(&had_it);
        had_it
    });
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    drop(had_it);
    change(&asking, cx, |asking| asking.lower = Lower::Closed);
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
}

#[gpui::test]
fn a_keyboard_that_has_moved_on_stays_there(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    let elsewhere = asking.update_in(cx, |asking, window, cx| {
        let elsewhere = cx.focus_handle();
        window.focus(&elsewhere);
        asking.lower = Lower::Closed;
        cx.notify();
        elsewhere
    });
    cx.run_until_parked();
    assert!(cx.update(|window, _| elsewhere.is_focused(window)));
}

#[gpui::test]
#[should_panic(expected = "name the field with first_focus")]
fn a_dialog_that_takes_the_keyboard_before_it_is_drawn_is_told_of(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    asking.update_in(cx, |asking, window, cx| {
        let field = asking.focus_of(LOWER[0], cx).unwrap();
        window.focus(&field);
        asking.lower = Lower::Open;
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
fn a_dialog_without_its_first_field_has_the_keyboard_itself(cx: &mut TestAppContext) {
    install(cx);
    let (asking, cx) = asking(cx);
    asking.update_in(cx, |asking, window, cx| {
        let page = asking.focus_of(PAGE, cx).unwrap();
        cx.on_focus_lost(window, move |_, window, cx| {
            let page = page.clone();
            window.defer(cx, move |window, _| window.focus(&page));
        })
        .detach();
        asking.begins_at = Some(cx.focus_handle());
    });
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    cx.simulate_keystrokes("escape");
    assert_eq!(heard(&asking, cx), ["lower"]);
}

#[gpui::test]
fn a_select_in_a_dialog_opens_its_menu_and_the_dialog_still_hears_escape(cx: &mut TestAppContext) {
    install(cx);
    cx.update(|cx| install_menu(cx, FirstLine));
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    cx.simulate_keystrokes("tab tab down escape");
    assert_eq!(heard(&asking, cx), ["picked", "lower"]);
}

#[gpui::test]
fn each_window_has_its_own_dialogs(cx: &mut TestAppContext) {
    install(cx);
    let mut other = cx.clone();
    let (first, one) = asking(cx);
    let (second, two) = asking(&mut other);
    change(&first, one, |asking| asking.lower = Lower::Open);
    change(&second, two, |asking| asking.lower = Lower::Open);
    let known =
        |cx: &mut VisualTestContext| cx.update(|_, cx| cx.global::<OpenModals>().windows.len());
    assert_eq!(known(two), 2);
    one.update(|window, _| window.remove_window());
    two.run_until_parked();
    assert_eq!(known(two), 1);
    two.simulate_input("ab");
    assert_eq!(typed(&second, two), ["", "ab", "", ""]);
}

#[gpui::test]
fn no_field_has_the_keyboard_behind_an_alert_and_the_top_one_has_it_afterwards(
    cx: &mut TestAppContext
) {
    install(cx);
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    cx.simulate_keystrokes("tab");
    let focused = |cx: &mut VisualTestContext| {
        settle(cx);
        cx.update(|window, cx| window.focused(cx))
    };
    let field = |index: usize, cx: &mut VisualTestContext| {
        asking.update(cx, |asking, cx| asking.focus_of(index, cx))
    };
    let window = cx.update(|window, _| window.window_handle().window_id());
    for (is_upper_open, expected) in [(false, LOWER[1]), (true, UPPER)] {
        cx.update(|_, cx| keep_alert(window, OpenAlert::default(), cx));
        change(&asking, cx, |asking| asking.is_upper_open = is_upper_open);
        assert_eq!(focused(cx), None);

        cx.update(|_, cx| end_alert(window, cx));
        let expected = field(expected, cx);
        assert_eq!(focused(cx), expected);
    }
}

#[gpui::test]
fn a_dialog_that_opens_behind_a_question_gives_the_keyboard_back_to_the_page(
    cx: &mut TestAppContext
) {
    install(cx);
    let (asking, cx) = asking(cx);
    let window = cx.update(|window, _| window.window_handle().window_id());
    cx.simulate_input("ab");
    cx.update(|_, cx| keep_alert(window, OpenAlert::default(), cx));
    settle(cx);
    change(&asking, cx, |asking| asking.lower = Lower::Open);
    cx.simulate_input("cd");
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
    assert_eq!(typed(&asking, cx), ["ab", "", "", ""]);

    cx.update(|_, cx| end_alert(window, cx));
    settle(cx);
    cx.simulate_input("ef");
    assert_eq!(typed(&asking, cx), ["ab", "ef", "", ""]);
    change(&asking, cx, |asking| asking.lower = Lower::Closed);
    cx.simulate_input("gh");
    assert_eq!(typed(&asking, cx), ["abgh", "ef", "", ""]);
}
