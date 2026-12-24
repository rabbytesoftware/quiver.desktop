use gpui::prelude::*;
use gpui::{div, Context, Modifiers, TestAppContext, Window};
use quiver_ui::NumberField;

use crate::{centre, open};

struct Host {
    value: Option<f64>,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().child(
            NumberField::new("num")
                .value(self.value)
                .range(0., 100.)
                .step(5.)
                .on_change(cx.processor(|this, v, _, cx| {
                    this.value = v;
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn typed_text_is_clamped_on_enter(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host { value: Some(10.0) });
    let field = centre(cx, "num");
    cx.simulate_click(field, Modifiers::none());
    // Select all is cmd-a on macOS; there ctrl-a is "move to line start".
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    });
    cx.simulate_input("999");
    cx.simulate_keystrokes("enter");
    assert_eq!(host.read_with(cx, |h, _| h.value), Some(100.0));
}

#[gpui::test]
fn arrow_up_steps_from_the_keyboard(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host { value: Some(10.0) });
    let field = centre(cx, "num");
    cx.simulate_click(field, Modifiers::none());
    cx.simulate_keystrokes("up up");
    assert_eq!(host.read_with(cx, |h, _| h.value), Some(20.0));
    cx.simulate_keystrokes("shift-up");
    assert_eq!(host.read_with(cx, |h, _| h.value), Some(70.0));
}

#[gpui::test]
fn stepping_stops_at_the_bounds(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host { value: Some(98.0) });
    let field = centre(cx, "num");
    cx.simulate_click(field, Modifiers::none());
    cx.simulate_keystrokes("up up");
    assert_eq!(host.read_with(cx, |h, _| h.value), Some(100.0));
    cx.simulate_keystrokes("shift-down shift-down shift-down");
    assert_eq!(host.read_with(cx, |h, _| h.value), Some(0.0));
}
