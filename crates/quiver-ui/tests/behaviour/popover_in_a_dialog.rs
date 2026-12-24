use gpui::prelude::*;
use gpui::{
    div, Context, Entity, FocusHandle, Modifiers, TestAppContext, VisualTestContext, Window,
};
use quiver_ui::{Button, Dialog, DialogPanel, Popover};

use crate::{centre, open};

const WIDTH: f32 = 200.0;

struct Host {
    focus: FocusHandle,
    is_popover_open: bool,
    is_dialog_open: bool,
    presses: usize,
}

impl Host {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            is_popover_open: false,
            is_dialog_open: true,
            presses: 0,
        }
    }

    fn state(&self) -> (bool, bool, usize) {
        (self.is_dialog_open, self.is_popover_open, self.presses)
    }

    fn popover(
        &self,
        cx: &mut Context<Self>,
    ) -> Popover {
        let close = cx.processor(|host: &mut Self, (), _, cx| {
            host.is_popover_open = false;
            cx.notify();
        });
        let press = cx.listener(|host: &mut Self, _, _, cx| {
            host.presses += 1;
            cx.notify();
        });
        Popover::new("popover", WIDTH, &self.focus, move |window, cx| {
            close((), window, cx);
        })
        .child(Button::new("inside").label("Inside").on_click(press))
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let show = cx.listener(|host: &mut Self, _, window, cx| {
            host.is_popover_open = true;
            window.focus(&host.focus);
            cx.notify();
        });
        let close = cx.processor(|host: &mut Self, (), _, cx| {
            host.is_dialog_open = false;
            cx.notify();
        });
        let popover = self.is_popover_open.then(|| self.popover(cx));
        let around = div()
            .id("around")
            .child(Button::new("show").label("Show").on_click(show))
            .children(popover);
        Dialog::new("dialog")
            .open(self.is_dialog_open)
            .show_close(false)
            .on_dismiss(move |window, cx| close((), window, cx))
            .child(DialogPanel::new().child(around))
    }
}

fn has_the_keyboard(
    host: &Entity<Host>,
    cx: &mut VisualTestContext,
) -> bool {
    let focus = host.read_with(cx, |host, _| host.focus.clone());
    cx.update(|window, cx| focus.contains_focused(window, cx))
}

#[gpui::test]
fn it_has_the_keyboard_and_the_pointer_until_it_is_dismissed(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, cx| Host::new(cx));
    cx.run_until_parked();
    let show = centre(cx, "show");
    cx.simulate_click(show, Modifiers::none());
    let inside = centre(cx, "inside");
    cx.simulate_click(inside, Modifiers::none());
    assert_eq!(host.read_with(cx, |host, _| host.state()), (true, true, 1));
    assert!(has_the_keyboard(&host, cx));
    cx.simulate_keystrokes("escape");
    assert_eq!(host.read_with(cx, |host, _| host.state()), (true, false, 1));
    cx.simulate_keystrokes("escape");
    assert_eq!(
        host.read_with(cx, |host, _| host.state()),
        (false, false, 1)
    );
}
