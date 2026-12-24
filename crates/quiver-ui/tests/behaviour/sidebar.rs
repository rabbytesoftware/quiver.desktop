use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, TestAppContext, VisualTestContext, Window};
use quiver_ui::{IconName, ModeBar, ModeTab, RowButton, RowFold, TreeRow};

use crate::{centre, open};

const BAR_WIDTH: f32 = 302.0;
const LONGEST_MOVE: Duration = Duration::from_secs(1);

struct Host {
    place: Option<usize>,
    is_open: bool,
    opened: usize,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tab = |name: &'static str| ModeTab::new(name, name, IconName::Books, IconName::Books);
        let pick = cx.processor(|this, index, _, cx| {
            this.place = Some(index);
            cx.notify();
        });
        let tabs = ["first", "second", "third"].map(tab).into();
        let caret = RowButton::caret("caret", "Open", self.is_open).on_click(cx.listener(
            |this, _, _, cx| {
                this.is_open = !this.is_open;
                cx.notify();
            },
        ));
        let row = TreeRow::new("row", div(), "Row")
            .trailing(caret)
            .on_click(cx.listener(|this, _, _, _| this.opened += 1));
        let inside = TreeRow::new("inside", div(), "Inside").into_any_element();
        div()
            .flex()
            .flex_col()
            .child(ModeBar::new("bar", BAR_WIDTH, tabs, pick).selected(self.place))
            .child(row)
            .child(RowFold::new("fold", self.is_open, 1, vec![inside]))
    }
}

fn host(place: Option<usize>) -> Host {
    Host {
        place,
        is_open: false,
        opened: 0,
    }
}

fn let_it_move(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(LONGEST_MOVE);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

#[gpui::test]
fn the_pill_slides_under_the_picked_mode(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| host(Some(0)));
    let start = cx.debug_bounds("mode-pill").unwrap();
    assert_eq!(start.origin.x, px(2.0));
    let third = centre(cx, "bar-2");
    cx.simulate_click(third, Modifiers::none());
    let_it_move(cx);
    assert_eq!(host.read_with(cx, |host, _| host.place), Some(2));
    assert_eq!(cx.debug_bounds("mode-pill").unwrap().origin.x, px(202.0));
}

#[gpui::test]
fn no_mode_shows_no_pill(cx: &mut TestAppContext) {
    let (_host, cx) = open(cx, |_, _| host(None));
    assert!(cx.debug_bounds("mode-pill").is_none());
}

#[gpui::test]
fn the_caret_shows_under_the_pointer_and_folds_without_opening_the_row(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| host(None));
    assert!(cx.debug_bounds("caret").is_none());
    let row = centre(cx, "row");
    cx.simulate_mouse_move(row, None, Modifiers::none());
    let caret = centre(cx, "caret");
    cx.simulate_click(caret, Modifiers::none());
    let_it_move(cx);
    assert_eq!(
        host.read_with(cx, |host, _| (host.is_open, host.opened)),
        (true, 0)
    );
    let fold = cx.debug_bounds("row-fold").unwrap();
    assert_eq!(fold.size.height, px(TreeRow::PITCH));
    cx.simulate_click(row, Modifiers::none());
    assert_eq!(host.read_with(cx, |host, _| host.opened), 1);
}
