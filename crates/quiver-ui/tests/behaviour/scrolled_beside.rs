use gpui::prelude::*;
use gpui::{
    div, point, px, Context, Entity, Focusable, Pixels, ScrollHandle, TestAppContext,
    VisualTestContext, Window,
};
use quiver_ui::{Button, InputState, RowTree, ScrollArea, SearchInput};

use crate::{centre, focus_first, open};

const VIEW: f32 = 200.0;
const LONG: f32 = 900.0;
const SCROLLED: f32 = 150.0;

struct AboveAList {
    search: Entity<InputState>,
    scroll: ScrollHandle,
    above: f32,
}

impl AboveAList {
    fn below(
        above: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            search: cx.new(|cx| InputState::new(window, cx)),
            scroll: ScrollHandle::new(),
            above,
        }
    }
}

impl Render for AboveAList {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let row = div().debug_selector(|| "row".into()).h(px(LONG));
        let tree = RowTree::new("tree", &self.scroll, vec![row.into_any_element()]).settled(true);
        let column = div()
            .child(div().h(px(self.above)))
            .child(Button::new("button").label("Button"))
            .child(SearchInput::new("search", &self.search))
            .child(div().h(px(VIEW)).child(tree))
            .child(div().h(px(LONG)));
        div()
            .size(px(VIEW))
            .child(ScrollArea::new("page").child(column))
    }
}

fn row_top(cx: &mut VisualTestContext) -> Pixels {
    cx.run_until_parked();
    cx.debug_bounds("row").unwrap().top()
}

#[gpui::test]
fn what_takes_the_keyboard_above_a_list_leaves_the_list_where_it_is(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| AboveAList::below(0.0, window, cx));
    host.read_with(cx, |host, _| {
        host.scroll.set_offset(point(px(0.0), px(-SCROLLED)));
    });
    cx.update(|window, _| window.refresh());
    let before = row_top(cx);
    focus_first(cx);
    assert_eq!(row_top(cx), before, "the button");
    cx.simulate_keystrokes("tab");
    assert_eq!(row_top(cx), before, "the search, with Tab");
    cx.update(|window, _| window.blur());
    let search = centre(cx, "search");
    cx.simulate_click(search, gpui::Modifiers::none());
    assert_eq!(row_top(cx), before, "the search, with a click");
}

#[gpui::test]
fn a_field_above_a_list_is_still_brought_into_view_by_the_page(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| AboveAList::below(LONG, window, cx));
    let search = host.read_with(cx, |host, _| host.search.clone());
    assert!(cx.debug_bounds("search").unwrap().top() > px(VIEW));
    cx.update(|window, cx| window.focus(&search.focus_handle(cx)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("search").unwrap().bottom() <= px(VIEW));
}
