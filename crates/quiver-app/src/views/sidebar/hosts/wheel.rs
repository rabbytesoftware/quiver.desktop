use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    canvas, App, Context, DispatchPhase, Entity, Hitbox, HitboxBehavior, ScrollWheelEvent,
    TouchPhase, Window,
};
use quiver_state::sidebar::{
    ListRest, OverviewEvent, PullStep, SwipeStep, WheelPhase, WheelSample,
};
use quiver_ui::SlideStage;

use super::crossing::Crossing;
use crate::views::sidebar::Sidebar;

const RESTS_AFTER: Duration = Duration::from_millis(130);

pub(in crate::views::sidebar) fn wheel_listener(sidebar: Entity<Sidebar>) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, area, window, _| listen(sidebar, area, window),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn listen(
    sidebar: Entity<Sidebar>,
    area: Hitbox,
    window: &mut Window,
) {
    window.on_mouse_event(
        move |event: &ScrollWheelEvent, phase, window, cx: &mut App| {
            if phase != DispatchPhase::Capture || !area.should_handle_scroll(window) {
                return;
            }
            let is_taken = sidebar.update(cx, |sidebar, cx| sidebar.take_wheel(event, window, cx));
            if is_taken {
                cx.stop_propagation();
            }
        },
    );
}

impl Sidebar {
    fn take_wheel(
        &mut self,
        event: &ScrollWheelEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let remote = self.app.read(cx).remote_control;
        if !remote.is_on() {
            return false;
        }
        let sample = self.sample(event, window, cx);
        self.wait_for_rest(cx);
        if self.hosts.swipe.is_under_way() || sample.is_sideways() {
            self.swipe(sample, cx);
            return true;
        }
        let overview = self.app.read(cx).overview;
        let step = self
            .hosts
            .pull
            .feed(sample, self.list_rest(), overview, remote);
        self.pull(step, cx);
        false
    }

    fn sample(
        &self,
        event: &ScrollWheelEvent,
        window: &Window,
        cx: &Context<Self>,
    ) -> WheelSample {
        let delta = event.delta.pixel_delta(window.line_height());
        let now = cx.background_executor().now();
        WheelSample {
            right: f64::from(f32::from(delta.x)),
            down: f64::from(f32::from(delta.y)),
            phase: match event.touch_phase {
                TouchPhase::Started => WheelPhase::Began,
                TouchPhase::Moved => WheelPhase::Moved,
                TouchPhase::Ended => WheelPhase::Ended,
            },
            at: now.saturating_duration_since(self.hosts.opened_at),
        }
    }

    fn list_rest(&self) -> ListRest {
        let scroll = &self.library.scroll;
        let viewport = f64::from(f32::from(scroll.bounds().size.height));
        ListRest {
            scrolled: -f64::from(f32::from(scroll.offset().y)),
            viewport,
            content: viewport + f64::from(f32::from(scroll.max_offset().height)),
        }
    }

    fn pull(
        &mut self,
        step: PullStep,
        cx: &mut Context<Self>,
    ) {
        let pulled = match step {
            PullStep::Dip(down) => Some(down as f32),
            PullStep::Rest | PullStep::Open | PullStep::Close => None,
        };
        if self.hosts.pulled != pulled {
            self.hosts.pulled = pulled;
            cx.notify();
        }
        let event = match step {
            PullStep::Open => OverviewEvent::PulledDown,
            PullStep::Close => OverviewEvent::PushedUp,
            PullStep::Rest | PullStep::Dip(_) => return,
        };
        self.app.update(cx, |app, cx| app.turn_overview(event, cx));
    }

    fn swipe(
        &mut self,
        sample: WheelSample,
        cx: &mut Context<Self>,
    ) {
        let (current, hosts) = self.place_among_hosts(cx);
        let step = self.hosts.swipe.feed(sample, current, hosts.len());
        self.follow_swipe(step, &hosts, cx);
    }

    fn place_among_hosts(
        &self,
        cx: &Context<Self>,
    ) -> (usize, Vec<String>) {
        let hosts = self.host_ids(cx);
        let current = hosts.iter().position(|host| host == self.library.host());
        (current.unwrap_or_default(), hosts)
    }

    fn follow_swipe(
        &mut self,
        step: SwipeStep,
        hosts: &[String],
        cx: &mut Context<Self>,
    ) {
        if self.is_crossing() {
            return;
        }
        match step {
            SwipeStep::Rest => return,
            SwipeStep::Follow(slide) => {
                let crossing = Crossing::held(slide, hosts[slide.to].clone());
                self.hosts.crossing = Some(crossing);
            }
            SwipeStep::GoTo(slide) => {
                self.release(SlideStage::Going, cx);
                self.switch_to(&hosts[slide.to], cx);
            }
            SwipeStep::SpringBack => self.release(SlideStage::Returning, cx),
        }
        cx.notify();
    }

    fn release(
        &mut self,
        stage: SlideStage,
        cx: &mut Context<Self>,
    ) {
        if let Some(crossing) = &mut self.hosts.crossing {
            crossing.stage = stage;
            self.settle(cx);
        }
    }

    fn wait_for_rest(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let timer = cx.background_executor().timer(RESTS_AFTER);
        self.hosts.wheel_rest = Some(cx.spawn(async move |sidebar, cx| {
            timer.await;
            sidebar.update(cx, Self::wheel_rested).ok();
        }));
    }

    fn wheel_rested(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.hosts.pull.rested();
        self.pull(PullStep::Rest, cx);
        let (current, hosts) = self.place_among_hosts(cx);
        let step = self.hosts.swipe.rested(current, hosts.len());
        self.follow_swipe(step, &hosts, cx);
    }
}
