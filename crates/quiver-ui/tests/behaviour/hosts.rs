use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    div, point, px, Context, Modifiers, ScrollDelta, ScrollHandle, ScrollWheelEvent,
    TestAppContext, VisualTestContext, Window,
};
use quiver_ui::{HostPanes, LeavingPane, RowTree, SlideStage, SlideTowards, TreeRow};

use crate::{centre, open, tap};

const WIDTH: f32 = 200.0;
const HEIGHT: f32 = 100.0;
const ROWS: usize = 8;
const FRAME: Duration = Duration::from_millis(1);
const HALFWAY: Duration = Duration::from_millis(100);

struct Host {
    slide: &'static str,
    stage: SlideStage,
    pulled: Option<f32>,
    left: ScrollHandle,
    shown: ScrollHandle,
    opened: Vec<String>,
}

impl Host {
    fn list(
        name: &'static str,
        scroll: &ScrollHandle,
        is_still: bool,
        cx: &Context<Self>,
    ) -> RowTree {
        let rows = (0..ROWS).map(|number| {
            let row = format!("{name}-{number}");
            TreeRow::new(
                gpui::ElementId::Name(row.clone().into()),
                div(),
                row.clone(),
            )
            .still(is_still)
            .on_click(cx.listener(move |host, _, _, _| host.opened.push(row.clone())))
            .into_any_element()
        });
        RowTree::new(name, scroll, rows.collect()).covered(is_still.then(div))
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let left = Self::list("left", &self.left, true, cx);
        let shown = Self::list("shown", &self.shown, false, cx).pulled(self.pulled);
        let leaving = LeavingPane::new(self.slide, left, SlideTowards::Next, self.stage);
        div()
            .w(px(WIDTH))
            .h(px(HEIGHT))
            .child(HostPanes::new("panes", shown).leaving(Some(leaving)))
    }
}

fn opened(
    stage: SlideStage,
    cx: &mut TestAppContext,
) -> (gpui::Entity<Host>, &mut VisualTestContext) {
    open(cx, move |_, _| Host {
        slide: "a-b",
        stage,
        pulled: None,
        left: ScrollHandle::new(),
        shown: ScrollHandle::new(),
        opened: Vec::new(),
    })
}

fn left_after(
    span: Duration,
    cx: &mut VisualTestContext,
) -> f32 {
    cx.executor().advance_clock(span);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    f32::from(cx.debug_bounds("left").unwrap().left())
}

fn turn(
    slide: &'static str,
    stage: SlideStage,
    host: &gpui::Entity<Host>,
    cx: &mut VisualTestContext,
) {
    host.update(cx, |host, cx| {
        (host.slide, host.stage) = (slide, stage);
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
fn a_slide_turns_back_where_it_is_and_another_one_starts_anew(cx: &mut TestAppContext) {
    let (host, cx) = opened(SlideStage::Held(0.25), cx);
    assert_eq!(left_after(FRAME, cx), -0.25 * WIDTH);
    turn("a-b", SlideStage::Going, &host, cx);
    let halfway = left_after(HALFWAY, cx);
    assert!(halfway < -0.25 * WIDTH && halfway > -WIDTH, "{halfway}");
    turn("a-b", SlideStage::Returning, &host, cx);
    let turned = left_after(FRAME, cx);
    assert!((turned - halfway).abs() < 5.0, "{turned} after {halfway}");
    turn("b-c", SlideStage::Going, &host, cx);
    assert!(left_after(FRAME, cx) > halfway / 2.0);
    assert_eq!(left_after(HostPanes::SLIDE, cx), -WIDTH);
}

#[gpui::test]
fn a_list_that_leaves_scrolls_but_no_key_and_no_click_reaches_it(cx: &mut TestAppContext) {
    let (host, cx) = opened(SlideStage::Held(0.0), cx);
    let row = centre(cx, "left-0");
    cx.simulate_click(row, Modifiers::none());
    cx.simulate_event(ScrollWheelEvent {
        position: row,
        delta: ScrollDelta::Pixels(point(px(0.0), px(-30.0))),
        ..ScrollWheelEvent::default()
    });
    let scrolled = host.read_with(cx, |host, _| host.left.offset().y);
    assert_eq!(scrolled, px(-30.0));
    cx.update(|window, _| window.focus_next());
    for _ in 0..ROWS {
        tap(cx, "enter");
        cx.simulate_keystrokes("tab");
    }
    let every: Vec<String> = (0..ROWS).map(|number| format!("shown-{number}")).collect();
    assert_eq!(host.read_with(cx, |host, _| host.opened.clone()), every);
}

#[gpui::test]
fn a_pulled_list_dips_and_springs_back(cx: &mut TestAppContext) {
    const DOWN: f32 = 12.0;
    let (host, cx) = opened(SlideStage::Going, cx);
    left_after(HostPanes::SLIDE, cx);
    let top = |cx: &mut VisualTestContext| cx.debug_bounds("shown-0").unwrap().top();
    let rest = top(cx);
    for (pulled, dip) in [(Some(DOWN), DOWN), (None, 0.0)] {
        host.update(cx, |host, cx| {
            host.pulled = pulled;
            cx.notify();
        });
        left_after(FRAME, cx);
        left_after(HostPanes::SLIDE, cx);
        assert_eq!(top(cx) - rest, px(dip), "{pulled:?}");
    }
}
