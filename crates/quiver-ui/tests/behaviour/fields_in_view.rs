use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Focusable, TestAppContext, Window};
use quiver_ui::{Input, InputState, ScrollArea, SearchInput};

use crate::open;

const VIEW: f32 = 200.0;
const ABOVE: f32 = 900.0;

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
        let page = div()
            .child(div().h(px(ABOVE)))
            .child(Input::new("plain", plain))
            .child(div().h(px(ABOVE)))
            .child(SearchInput::new("search", search));
        div()
            .size(px(VIEW))
            .child(ScrollArea::new("page").child(page))
    }
}

#[gpui::test]
fn a_field_that_takes_the_keyboard_comes_into_view(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        fields: [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx))),
    });
    let fields = host.read_with(cx, |host, _| host.fields.clone());
    for (field, name) in fields.iter().zip(["plain", "search"]) {
        assert!(cx.debug_bounds(name).unwrap().top() > px(VIEW), "{name}");
        cx.update(|window, cx| window.focus(&field.focus_handle(cx)));
        cx.run_until_parked();
        assert!(
            cx.debug_bounds(name).unwrap().bottom() <= px(VIEW),
            "{name}"
        );
    }
}
