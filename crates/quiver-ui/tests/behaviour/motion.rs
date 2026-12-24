use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, Context, TestAppContext, VisualTestContext, Window};
use quiver_ui::{HostPanes, LeavingPane, SlideStage, SlideTowards, Toast, ToastKind, WantedMotion};

use crate::open;

const WIDTH: f32 = 300.0;

struct Host {
    is_moved: bool,
}

impl Host {
    fn panes(&self) -> HostPanes {
        let pane = |name: &'static str| div().size_full().debug_selector(move || name.into());
        let stage = match self.is_moved {
            true => SlideStage::Going,
            false => SlideStage::Held(0.0),
        };
        let leaving = LeavingPane::new("a-b", pane("left"), SlideTowards::Next, stage);
        HostPanes::new("panes", pane("shown")).leaving(Some(leaving))
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(WIDTH))
            .child(div().h(px(100.0)).child(self.panes()))
            .child(Toast::new(ToastKind::Success, "Saved"))
    }
}

fn place_of(
    selector: &'static str,
    cx: &mut VisualTestContext,
) -> [f32; 2] {
    let origin = cx.debug_bounds(selector).expect(selector).origin;
    [f32::from(origin.x), f32::from(origin.y)]
}

fn moved_in(
    wanted: WantedMotion,
    cx: &mut TestAppContext,
) -> [[f32; 2]; 2] {
    cx.update(|cx| wanted.install(cx));
    let (host, cx) = open(cx, |_, _| Host { is_moved: false });
    host.update(cx, |host, cx| {
        host.is_moved = true;
        cx.notify();
    });
    cx.run_until_parked();
    ["left", "toast"].map(|selector| place_of(selector, cx))
}

#[gpui::test]
fn a_view_sets_out_and_is_there_at_once_when_less_motion_is_wanted(cx: &mut TestAppContext) {
    assert_eq!(moved_in(WantedMotion::Full, cx), [[0.0, 0.0], [0.0, 110.0]]);
    let arrived = [[-WIDTH, 0.0], [0.0, 100.0]];
    assert_eq!(moved_in(WantedMotion::Reduced, cx), arrived);
}

#[gpui::test]
fn a_host_that_leaves_is_waited_for_only_while_it_slides(cx: &mut TestAppContext) {
    for (wanted, span) in [
        (WantedMotion::Full, HostPanes::SLIDE),
        (WantedMotion::Reduced, Duration::ZERO),
    ] {
        cx.update(|cx| wanted.install(cx));
        assert_eq!(cx.read(HostPanes::slides_for), span, "{wanted:?}");
    }
}
