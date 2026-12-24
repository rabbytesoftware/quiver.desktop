use std::cell::RefCell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Modifiers, SharedString, TestAppContext, Window};
use quiver_ui::{install_menu, MenuLine, MenuPlace, PickFn, Select, SelectOption, SystemMenu};

use crate::{centre, focus_first, open, tap};

const BORDER: f32 = 1.0;

type Shown = Rc<RefCell<Vec<(MenuPlace, Vec<MenuLine>)>>>;

struct PicksTheLast(Shown);

impl SystemMenu for PicksTheLast {
    fn open(
        &self,
        place: MenuPlace,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let last = lines.len() - 1;
        self.0.borrow_mut().push((place, lines));
        on_pick(Some(last), window, cx);
    }
}

struct Host {
    value: SharedString,
    is_disabled: bool,
}

impl Host {
    fn enabled() -> Self {
        Self {
            value: "a".into(),
            is_disabled: false,
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().w(px(200.)).child(
            Select::new("sel")
                .options(vec![
                    SelectOption::new("a", "Alpha"),
                    SelectOption::new("b", "Beta"),
                ])
                .value(Some(self.value.clone()))
                .disabled(self.is_disabled)
                .on_change(cx.processor(|this, value, _, cx| {
                    this.value = value;
                    cx.notify();
                })),
        )
    }
}

fn menu(cx: &mut TestAppContext) -> Shown {
    let shown = Shown::default();
    let menu = PicksTheLast(shown.clone());
    cx.update(|cx| install_menu(cx, menu));
    shown
}

#[gpui::test]
fn a_click_opens_the_system_menu_with_the_current_choice_checked(cx: &mut TestAppContext) {
    let shown = menu(cx);
    let (host, cx) = open(cx, |_, _| Host::enabled());
    let trigger = centre(cx, "sel");
    cx.simulate_click(trigger, Modifiers::none());
    let lines = vec![
        MenuLine::Checked("Alpha".into()),
        MenuLine::Item("Beta".into()),
    ];
    assert_eq!(*shown.borrow(), vec![(MenuPlace::AtPointer, lines)]);
    assert_eq!(host.read_with(cx, |host, _| host.value.clone()), "b");
}

#[gpui::test]
fn down_opens_the_menu_from_the_keyboard(cx: &mut TestAppContext) {
    let shown = menu(cx);
    let (_host, cx) = open(cx, |_, _| Host::enabled());
    focus_first(cx);
    let trigger = cx.debug_bounds("sel").unwrap();
    let inside = trigger.inset(px(BORDER));
    cx.simulate_keystrokes("down");
    tap(cx, "enter");
    let places: Vec<MenuPlace> = shown.borrow().iter().map(|(place, _)| *place).collect();
    assert_eq!(places, [inside, trigger].map(MenuPlace::Under));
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
