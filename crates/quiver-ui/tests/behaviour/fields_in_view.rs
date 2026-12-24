use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Focusable, Modifiers, Pixels, TestAppContext, Window};
use quiver_ui::{Input, InputState, ScrollArea, SearchInput};

use crate::{focus_first, open};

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

struct NearTheEdge {
    field: Entity<InputState>,
    above: f32,
}

impl Render for NearTheEdge {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let page = div()
            .child(div().h(px(self.above)))
            .child(Input::new("field", &self.field))
            .child(div().h(px(ABOVE)));
        div()
            .size(px(VIEW))
            .child(ScrollArea::new("page").child(page))
    }
}

fn moved_by(
    above: f32,
    cx: &mut TestAppContext,
    focus: impl FnOnce(&mut gpui::VisualTestContext),
) -> Pixels {
    let (_, cx) = open(cx, move |window, cx| NearTheEdge {
        field: cx.new(|cx| InputState::new(window, cx)),
        above,
    });
    let before = cx.debug_bounds("field").unwrap().top();
    focus(cx);
    cx.run_until_parked();
    before - cx.debug_bounds("field").unwrap().top()
}

fn click_the_top(cx: &mut gpui::VisualTestContext) {
    let top = cx.debug_bounds("field").unwrap().origin;
    let just_inside = gpui::point(px(30.0), px(4.0));
    cx.simulate_click(top + just_inside, Modifiers::none());
    assert!(cx.update(|window, cx| window.focused(cx).is_some()));
}

#[gpui::test]
fn a_click_moves_only_a_field_that_is_cut(cx: &mut TestAppContext) {
    const CLOSE: f32 = 150.0;
    const CUT: f32 = 185.0;
    assert_eq!(moved_by(CLOSE, cx, click_the_top), px(0.0));
    assert!(moved_by(CLOSE, cx, focus_first) > px(0.0));
    assert!(moved_by(CUT, cx, click_the_top) > px(0.0));
}
