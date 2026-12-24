use gpui::prelude::*;
use gpui::{div, Context, Entity, Focusable, TestAppContext, VisualTestContext, Window};
use quiver_ui::{Dialog, Input, InputState, Sheet};

use crate::open;

struct Page {
    fields: [Entity<InputState>; 2],
    has_sheet: bool,
    is_open: bool,
}

impl Render for Page {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let [below, inside] = &self.fields;
        let first = inside.focus_handle(cx);
        let inside = Input::new("inside", inside);
        let modal = match self.has_sheet {
            true => Sheet::new("over")
                .open(self.is_open)
                .child(inside)
                .into_any_element(),
            false => Dialog::new("over")
                .open(self.is_open)
                .first_focus(&first)
                .child(inside)
                .into_any_element(),
        };
        div()
            .size_full()
            .child(Input::new("below", below))
            .child(modal)
    }
}

#[gpui::test]
fn the_keyboard_goes_back_to_where_it_was_when_the_modal_opened(cx: &mut TestAppContext) {
    for has_sheet in [false, true] {
        let (page, cx) = open(cx, move |window, cx| Page {
            fields: [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx))),
            has_sheet,
            is_open: false,
        });
        let turn = |is_open: bool, cx: &mut VisualTestContext| {
            page.update(cx, |page, cx| {
                page.is_open = is_open;
                cx.notify();
            });
            cx.run_until_parked();
        };
        let below = page.read_with(cx, |page, cx| page.fields[0].focus_handle(cx));
        cx.update(|window, _| window.focus(&below));
        cx.simulate_input("ab");
        turn(true, cx);
        assert!(!cx.update(|window, _| below.is_focused(window)));
        turn(false, cx);
        cx.simulate_input("cd");
        let typed = page.read_with(cx, |page, cx| page.fields[0].read(cx).value().to_string());
        assert_eq!(typed, "abcd", "a sheet: {has_sheet}");
    }
}
