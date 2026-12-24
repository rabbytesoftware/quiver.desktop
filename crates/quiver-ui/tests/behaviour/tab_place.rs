use gpui::prelude::*;
use gpui::{div, px, Context, Entity, FocusHandle, TestAppContext, VisualTestContext, Window};
use quiver_ui::{Button, KeepsPlace};

use crate::{focus_first, open, tap};

const EVERY: [&str; 4] = ["first", "going", "beside", "last"];

struct Host {
    pressed: Vec<&'static str>,
    gone: &'static str,
    is_page_first: bool,
    is_beside_off: bool,
    around: FocusHandle,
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
            let beside = (self.gone != "both").then_some(beside);
            row.children((self.gone != "going" && self.gone != "both").then_some(going))
                .children(beside.map(|beside| beside.disabled(self.is_beside_off)))
        });
        let page = page.unwrap_or_else(div);
        let page = page
            .w(px(400.0))
            .child(first)
            .children(row.filter(|_| self.gone != "row, though built"))
            .child(last);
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
fn the_nearest_control_that_is_left_takes_the_keyboard(cx: &mut TestAppContext) {
    for is_page_first in [true, false] {
        for (gone, next) in [
            ("going", "beside"),
            ("row", "first"),
            ("row, though built", "first"),
        ] {
            let (host, cx) = on_the_second(is_page_first, cx);
            leave_out(gone, &host, cx);
            assert_eq!(pressed(&host, cx), Some(next), "{gone} {is_page_first}");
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
fn a_row_that_is_still_drawn_keeps_the_place_without_a_control_to_press(cx: &mut TestAppContext) {
    for is_page_first in [true, false] {
        for gone in ["going", "both"] {
            for (key, next) in [("tab", "last"), ("shift-tab", "first")] {
                let (host, cx) = on_the_second(is_page_first, cx);
                host.update(cx, |host, _| host.is_beside_off = true);
                leave_out(gone, &host, cx);
                cx.run_until_parked();
                let has_ring = cx.debug_bounds("beside-focused").is_some();
                assert_eq!(has_ring, gone == "going", "{gone}");
                cx.simulate_keystrokes(key);
                assert_eq!(pressed(&host, cx), Some(next), "{gone} {key}");
            }
        }
    }
}

#[gpui::test]
fn a_control_that_goes_behind_another_window_leaves_the_keyboard_to_its_row(
    cx: &mut TestAppContext
) {
    for is_page_first in [true, false] {
        for (gone, next) in [
            ("nothing", "going"),
            ("going", "beside"),
            ("row", "first"),
            ("row, though built", "first"),
        ] {
            let (host, cx) = on_the_second(is_page_first, cx);
            cx.deactivate_window();
            leave_out(gone, &host, cx);
            cx.run_until_parked();
            cx.update(|window, _| window.activate_window());
            assert_eq!(pressed(&host, cx), Some(next), "{gone} {is_page_first}");
        }
    }
}
