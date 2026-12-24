use gpui::prelude::*;
use gpui::{
    div, point, px, Context, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, Window,
};
use quiver_ui::{Input, InputLook, InputState, ScrollArea};

use crate::{focus_first, open};

const VIEW: f32 = 200.0;
const BELOW: f32 = 900.0;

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
            .child(Input::new("field", &self.field).look(InputLook::Setting))
            .child(div().h(px(BELOW)));
        div()
            .size(px(VIEW))
            .child(ScrollArea::new("page").child(page))
    }
}

fn moved_by(
    above: f32,
    cx: &mut TestAppContext,
    focus: impl FnOnce(&mut VisualTestContext),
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

fn click_below_the_top(
    down: f32,
    cx: &mut VisualTestContext,
) {
    let top = cx.debug_bounds("field").unwrap().origin;
    cx.simulate_click(top + point(px(30.0), px(down)), Modifiers::none());
    assert!(cx.update(|window, cx| window.focused(cx).is_some()));
}

#[gpui::test]
fn a_click_moves_only_a_field_that_is_cut(cx: &mut TestAppContext) {
    const CLOSE: f32 = 150.0;
    const CUT: f32 = 185.0;
    const ON_THE_BORDER: f32 = 0.5;
    const INSIDE: f32 = 4.0;
    for down in [ON_THE_BORDER, INSIDE] {
        let moved = moved_by(CLOSE, cx, |cx| click_below_the_top(down, cx));
        assert_eq!(moved, px(0.0), "{down}");
    }
    assert!(moved_by(CLOSE, cx, focus_first) > px(0.0));
    assert!(moved_by(CUT, cx, |cx| click_below_the_top(INSIDE, cx)) > px(0.0));
}
