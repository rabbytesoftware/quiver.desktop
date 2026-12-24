use gpui::prelude::*;
use gpui::{div, px, Context, TestAppContext, VisualTestContext, Window};
use quiver_ui::{Button, KeepsPlace};

use crate::{focus_first, open};

const EVERY: [&str; 4] = ["first", "going", "beside", "last"];

struct Host {
    pressed: Vec<&'static str>,
    has_gone: bool,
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
        let row = div()
            .keeps_place("row", window, cx)
            .children((!self.has_gone).then_some(going))
            .child(beside);
        div()
            .keeps_place("page", window, cx)
            .w(px(400.0))
            .child(first)
            .child(row)
            .child(last)
    }
}

fn pressed_after(
    key: &str,
    host: &gpui::Entity<Host>,
    cx: &mut VisualTestContext,
) -> Option<&'static str> {
    cx.simulate_keystrokes(key);
    crate::tap(cx, "enter");
    host.read_with(cx, |host, _| host.pressed.last().copied())
}

#[gpui::test]
fn the_keyboard_goes_on_beside_a_control_that_has_gone(cx: &mut TestAppContext) {
    for (key, next) in [("tab", "beside"), ("shift-tab", "first")] {
        let (host, cx) = open(cx, |_, _| Host {
            pressed: Vec::new(),
            has_gone: false,
        });
        cx.update(|window, _| window.activate_window());
        focus_first(cx);
        assert_eq!(pressed_after("tab", &host, cx), Some("going"));
        host.update(cx, |host, cx| {
            host.has_gone = true;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(pressed_after(key, &host, cx), Some(next), "{key}");
    }
}
