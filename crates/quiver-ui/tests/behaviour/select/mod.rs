mod host;
mod picks_the_last;

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Modifiers, TestAppContext};
use quiver_ui::{install_menu, MenuLine, MenuPlace};

use crate::{centre, focus_first, open, tap};
use host::Host;
use picks_the_last::PicksTheLast;

type Shown = Rc<RefCell<Vec<(MenuPlace, Vec<MenuLine>)>>>;

fn menu(cx: &mut TestAppContext) -> Shown {
    let shown = Shown::default();
    let menu = PicksTheLast(shown.clone());
    cx.update(|cx| install_menu(cx, menu));
    shown
}

#[gpui::test]
fn a_click_opens_the_system_menu_under_the_button_with_the_current_choice_checked(
    cx: &mut TestAppContext
) {
    let shown = menu(cx);
    let (host, cx) = open(cx, |_, _| Host::enabled());
    let trigger = cx.debug_bounds("sel").unwrap();
    cx.simulate_click(trigger.center(), Modifiers::none());
    let lines = vec![
        MenuLine::Checked("Alpha".into()),
        MenuLine::Item("Beta".into()),
    ];
    assert_eq!(*shown.borrow(), vec![(MenuPlace::Under(trigger), lines)]);
    assert_eq!(host.read_with(cx, |host, _| host.value.clone()), "b");
}

#[gpui::test]
fn down_opens_the_menu_from_the_keyboard(cx: &mut TestAppContext) {
    let shown = menu(cx);
    let (_host, cx) = open(cx, |_, _| Host::enabled());
    focus_first(cx);
    let trigger = cx.debug_bounds("sel").unwrap();
    cx.simulate_keystrokes("down");
    tap(cx, "enter");
    let places: Vec<MenuPlace> = shown.borrow().iter().map(|(place, _)| *place).collect();
    assert_eq!(places, [trigger, trigger].map(MenuPlace::Under));
}

#[gpui::test]
fn a_disabled_select_opens_nothing(cx: &mut TestAppContext) {
    let shown = menu(cx);
    let (_host, cx) = open(cx, |_, _| Host {
        is_disabled: true,
        ..Host::enabled()
    });
    let trigger = centre(cx, "sel");
    cx.simulate_click(trigger, Modifiers::none());
    assert!(shown.borrow().is_empty());
}
