use gpui::prelude::*;
use gpui::{div, point, px, Context, Modifiers, TestAppContext, VisualTestContext, Window};
use quiver_ui::{Button, Dialog, DialogPanel, Sheet, SheetPanel};

use crate::{centre, open, tap};

struct Host {
    has_sheet: bool,
    is_open: bool,
}

impl Host {
    fn with_dialog() -> Self {
        Self {
            has_sheet: false,
            is_open: true,
        }
    }

    fn with_sheet() -> Self {
        Self {
            has_sheet: true,
            is_open: true,
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let close = cx.processor(|host: &mut Self, (), _, cx| {
            host.is_open = false;
            cx.notify();
        });
        if self.has_sheet {
            let sheet = Sheet::new("modal")
                .open(self.is_open)
                .on_dismiss(move |window, cx| close((), window, cx))
                .child(SheetPanel::new().child("Inside"));
            return div().size_full().child(sheet);
        }
        let dialog = Dialog::new("modal")
            .open(self.is_open)
            .on_dismiss(move |window, cx| close((), window, cx))
            .child(DialogPanel::new().child("Inside"));
        div().size_full().child(dialog)
    }
}

const HOSTS: [fn() -> Host; 2] = [Host::with_dialog, Host::with_sheet];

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

const INSIDE: [&str; 2] = ["first", "second"];

#[derive(Default)]
struct Behind {
    pressed: Vec<&'static str>,
}

impl Behind {
    fn button(
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> Button {
        let press = cx.listener(move |view: &mut Self, _, _, _| view.pressed.push(id));
        Button::new(id).label(id).on_click(press)
    }
}

impl Render for Behind {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let inside = INSIDE.map(|id| Self::button(id, cx));
        let dialog = Dialog::new("modal")
            .open(true)
            .show_close(false)
            .child(DialogPanel::new().children(inside));
        div()
            .size_full()
            .child(Self::button("before", cx))
            .child(dialog)
            .child(Self::button("after", cx))
    }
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

struct Empty;

impl Render for Empty {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let dialog = Dialog::new("modal").open(true).show_close(false);
        div()
            .size_full()
            .child(Button::new("before").label("before"))
            .child(dialog)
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
