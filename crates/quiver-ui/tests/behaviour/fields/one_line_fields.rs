use gpui::prelude::*;
use gpui::{div, Context, Entity, Focusable, Modifiers, TestAppContext, Window};
use quiver_ui::{CodeField, Input, InputState, SearchInput};

use crate::open;

struct Host {
    fields: [Entity<InputState>; 3],
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let [plain, search, code] = &self.fields;
        div()
            .child(Input::new("plain", plain))
            .child(SearchInput::new("search", search))
            .child(CodeField::new("code", code, 6))
    }
}

#[gpui::test]
fn enter_types_no_line_break(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        fields: [(); 3].map(|()| cx.new(|cx| InputState::new(window, cx))),
    });
    let fields = host.read_with(cx, |host, _| host.fields.clone());
    for field in fields {
        cx.update(|window, cx| window.focus(&field.focus_handle(cx)));
        cx.simulate_input("lab");
        cx.simulate_keystrokes("enter");
        let typed = field.read_with(cx, |field, _| field.value());
        assert_eq!(typed, "lab");
    }
}

#[gpui::test]
fn a_press_on_a_code_goes_on_after_the_last_digit(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        fields: [(); 3].map(|()| cx.new(|cx| InputState::new(window, cx))),
    });
    let code = host.read_with(cx, |host, _| host.fields[2].clone());
    for digits in ["481", "920"] {
        let at = cx.debug_bounds("code").unwrap().center();
        cx.simulate_click(at, Modifiers::none());
        cx.simulate_input(digits);
    }
    cx.simulate_keystrokes("backspace");
    code.read_with(cx, |code, _| assert_eq!(code.value(), "48192"));
}
