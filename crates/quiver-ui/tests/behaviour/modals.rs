use gpui::prelude::*;
use gpui::{div, point, px, Context, Modifiers, TestAppContext, VisualTestContext, Window};
use quiver_ui::{Dialog, DialogPanel, Sheet, SheetPanel};

use crate::{centre, open};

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
