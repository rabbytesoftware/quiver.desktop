use gpui::prelude::*;
use gpui::{div, Context, Entity, Focusable, TestAppContext, Window};
use quiver_ui::{Input, InputState, SearchInput};

use crate::open;

struct Host {
    fields: [Entity<InputState>; 2],
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let [plain, search] = &self.fields;
        div()
            .child(Input::new("plain", plain))
            .child(SearchInput::new("search", search))
    }
}

#[gpui::test]
fn enter_types_no_line_break(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        fields: [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx))),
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
