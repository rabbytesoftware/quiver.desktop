use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, size, Bounds, Context, Modifiers, Pixels, TestAppContext, Window};
use quiver_ui::{tooltip, IconButton, IconName};

use crate::{centre, open};

const APPEARS_AFTER: Duration = Duration::from_millis(500);
const HEIGHT: f32 = 400.0;

struct Host;

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let button =
            |id: &'static str| IconButton::new(id, IconName::Gear).tooltip(tooltip("Hide sidebar"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_between()
            .child(button("top"))
            .child(button("bottom"))
    }
}

fn tooltip_of(
    button: &'static str,
    cx: &mut TestAppContext,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let (_, cx) = open(cx, |_, _| Host);
    cx.simulate_resize(size(px(HEIGHT), px(HEIGHT)));
    let at = centre(cx, button);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.executor().advance_clock(APPEARS_AFTER);
    cx.run_until_parked();
    let bounds = [button, "tooltip"].map(|name| cx.debug_bounds(name).expect(name));
    (bounds[0], bounds[1])
}

#[gpui::test]
fn a_tooltip_opens_below_a_button_at_the_top_of_the_window(cx: &mut TestAppContext) {
    let (button, tip) = tooltip_of("top", cx);
    assert_eq!(tip.top(), button.bottom() + px(6.0));
}

#[gpui::test]
fn a_tooltip_opens_above_a_button_with_room_over_it(cx: &mut TestAppContext) {
    let (button, tip) = tooltip_of("bottom", cx);
    assert_eq!(tip.bottom(), button.top() - px(6.0));
}
