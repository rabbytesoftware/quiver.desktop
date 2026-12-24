use gpui::prelude::*;
use gpui::{
    div, point, px, Context, Entity, FocusHandle, Modifiers, TestAppContext, VisualTestContext,
    Window,
};
use quiver_ui::{Button, KeepsPlace};

use crate::{focus_first, open, tap};

const EVERY: [&str; 4] = ["first", "going", "beside", "last"];

struct Host {
    pressed: Vec<&'static str>,
    gone: &'static str,
    is_page_first: bool,
    is_beside_off: bool,
    around: FocusHandle,
    field: FocusHandle,
}

impl Host {
    fn new(
        is_page_first: bool,
        cx: &Context<Self>,
    ) -> Self {
        Self {
            pressed: Vec::new(),
            gone: "nothing",
            is_page_first,
            is_beside_off: false,
            around: cx.focus_handle(),
            field: cx.focus_handle(),
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let host = cx.entity();
        let [first, going, beside, last] = EVERY.map(|name| {
            let host = host.clone();
            Button::new(name)
                .label(name)
                .on_click(move |_, _, cx| host.update(cx, |host, _| host.pressed.push(name)))
        });
        let order = match self.is_page_first {
            true => ["page", "row"],
            false => ["row", "page"],
        };
        let kept = order.map(|name| {
            let is_built = self.gone != name;
            is_built.then(|| div().keeps_place(name, window, cx))
        });
        let [page, row] = match (self.is_page_first, kept) {
            (true, places) => places,
            (false, [row, page]) => [page, row],
        };
        let row = row.map(|row| {
            let field = (self.gone != "both").then(|| div().track_focus(&self.field));
            let beside = (self.gone != "both").then_some(beside);
            row.children((self.gone != "going" && self.gone != "both").then_some(going))
                .children(beside.map(|beside| beside.disabled(self.is_beside_off)))
                .children(field)
        });
        let row = row.filter(|_| self.gone != "row, though built");
        let shown = div().child(first).children(row).child(last);
        let page = match page {
            Some(page) => page
                .w(px(400.0))
                .h(px(300.0))
                .child(shown)
                .into_any_element(),
            None => shown.w(px(400.0)).into_any_element(),
        };
        div().track_focus(&self.around).child(page)
    }
}

fn on_the_second(
    is_page_first: bool,
    cx: &mut TestAppContext,
) -> (Entity<Host>, &mut VisualTestContext) {
    let (host, cx) = open(cx, move |_, cx| Host::new(is_page_first, cx));
    cx.update(|window, _| window.activate_window());
    focus_first(cx);
    cx.simulate_keystrokes("tab");
    assert_eq!(pressed(&host, cx), Some("going"));
    (host, cx)
}

fn leave_out(
    gone: &'static str,
    host: &Entity<Host>,
    cx: &mut VisualTestContext,
) {
    host.update(cx, |host, cx| {
        host.gone = gone;
        cx.notify();
    });
}

fn pressed(
    host: &Entity<Host>,
    cx: &mut VisualTestContext,
) -> Option<&'static str> {
    cx.run_until_parked();
    tap(cx, "enter");
    host.read_with(cx, |host, _| host.pressed.last().copied())
}

#[gpui::test]
fn enter_does_nothing_where_a_control_has_gone_and_tab_goes_on_beside_it(cx: &mut TestAppContext) {
    for is_page_first in [true, false] {
        for (gone, next) in [
            ("going", "beside"),
            ("row", "first"),
            ("row, though built", "first"),
        ] {
            for key in ["enter", "space"] {
                let (host, cx) = on_the_second(is_page_first, cx);
                leave_out(gone, &host, cx);
                cx.run_until_parked();
                tap(cx, key);
                let presses = host.read_with(cx, |host, _| host.pressed.clone());
                assert_eq!(presses, ["going"], "{gone} {is_page_first} {key}");
                cx.simulate_keystrokes("tab");
                assert_eq!(pressed(&host, cx), Some(next), "{gone} {is_page_first}");
            }
        }
    }
}

#[gpui::test]
fn a_place_that_was_named_keeps_the_keyboard(cx: &mut TestAppContext) {
    for is_page_first in [true, false] {
        for gone in ["going", "row", "row, though built"] {
            let (host, cx) = on_the_second(is_page_first, cx);
            let named = host.read_with(cx, |host, _| host.around.clone());
            cx.update(|window, _| window.focus(&named));
            leave_out(gone, &host, cx);
            cx.run_until_parked();
            let focused = cx.update(|window, cx| window.focused(cx));
            assert_eq!(focused, Some(named), "{gone} {is_page_first}");
        }
    }
}

#[gpui::test]
fn a_disabled_control_beside_never_gets_the_keyboard_by_itself(cx: &mut TestAppContext) {
    for is_page_first in [true, false] {
        for (gone, is_still_off, key, next) in [
            ("going", false, "tab", "beside"),
            ("going", false, "shift-tab", "first"),
            ("going", true, "tab", "last"),
            ("both", true, "tab", "last"),
        ] {
            let (host, cx) = on_the_second(is_page_first, cx);
            host.update(cx, |host, _| host.is_beside_off = true);
            leave_out(gone, &host, cx);
            cx.run_until_parked();
            host.update(cx, |host, _| host.is_beside_off = is_still_off);
            leave_out(gone, &host, cx);
            assert_eq!(pressed(&host, cx), Some("going"), "{gone} {key}");
            cx.simulate_keystrokes(key);
            assert_eq!(pressed(&host, cx), Some(next), "{gone} {key}");
        }
    }
}

#[gpui::test]
fn a_control_that_goes_behind_another_window_leaves_the_keyboard_to_its_row(
    cx: &mut TestAppContext
) {
    for is_page_first in [true, false] {
        for (gone, next) in [
            ("nothing", "beside"),
            ("going", "beside"),
            ("row", "first"),
            ("row, though built", "first"),
        ] {
            let (host, cx) = on_the_second(is_page_first, cx);
            cx.deactivate_window();
            leave_out(gone, &host, cx);
            cx.run_until_parked();
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            cx.simulate_keystrokes("tab");
            assert_eq!(pressed(&host, cx), Some(next), "{gone} {is_page_first}");
        }
    }
}

#[gpui::test]
fn two_controls_that_go_behind_another_window_leave_the_keyboard_to_their_row(
    cx: &mut TestAppContext
) {
    for is_page_first in [true, false] {
        for (then, next) in [("both", "last"), ("row", "first")] {
            let (host, cx) = on_the_second(is_page_first, cx);
            host.update(cx, |host, _| host.is_beside_off = true);
            leave_out("going", &host, cx);
            cx.deactivate_window();
            leave_out(then, &host, cx);
            cx.run_until_parked();
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            cx.simulate_keystrokes("tab");
            assert_eq!(pressed(&host, cx), Some(next), "{then} {is_page_first}");
        }
    }
}

#[gpui::test]
fn what_had_the_keyboard_last_behind_another_window_is_what_counts(cx: &mut TestAppContext) {
    for is_page_first in [true, false] {
        let (host, cx) = on_the_second(is_page_first, cx);
        cx.deactivate_window();
        let field = host.read_with(cx, |host, _| host.field.clone());
        cx.update(|window, _| window.focus(&field));
        cx.run_until_parked();
        leave_out("both", &host, cx);
        cx.run_until_parked();
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        assert_eq!(pressed(&host, cx), Some("last"), "{is_page_first}");
    }
}

#[gpui::test]
fn a_click_on_empty_space_is_left_to_what_is_around_the_place(cx: &mut TestAppContext) {
    let (host, cx) = on_the_second(true, cx);
    let last = cx.debug_bounds("last").unwrap();
    let empty = point(px(200.0), px(290.0));
    assert!(last.bottom() < empty.y);
    cx.simulate_click(empty, Modifiers::none());
    cx.run_until_parked();
    let around = host.read_with(cx, |host, _| host.around.clone());
    assert!(cx.update(|window, _| around.is_focused(window)));
}
