use gpui::prelude::*;
use gpui::{
    canvas, App, Bounds, DispatchPhase, ElementId, Entity, Hitbox, HitboxBehavior, Hsla,
    MouseExitEvent, MouseMoveEvent, Pixels, Window,
};

use crate::motion::eased_color::between;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::motion::pointer_seen::PointerSeen;
use crate::style::ids::child_id;

const AWAY: f32 = 0.0;
const THERE: f32 = 1.0;

pub struct PointerGlide {
    seen: Entity<PointerSeen>,
    share: f32,
}

impl PointerGlide {
    pub fn over(
        id: &ElementId,
        pace: Pace,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id = child_id(id, "over");
        let seen = window.use_keyed_state(id.clone(), cx, |_, _| PointerSeen::default());
        let target = match *seen.read(cx) {
            PointerSeen::Over => THERE,
            PointerSeen::Beside | PointerSeen::OutOfTheWindow => AWAY,
        };
        let share = glided(child_id(&id, "glide"), target, pace, window, cx);
        Self { seen, share }
    }

    pub fn is_there(
        &self,
        cx: &App,
    ) -> bool {
        *self.seen.read(cx) == PointerSeen::Over
    }

    pub fn wash(
        &self,
        full: Hsla,
    ) -> Hsla {
        full.opacity(self.share)
    }

    pub fn color(
        &self,
        rest: Hsla,
        there: Hsla,
    ) -> Hsla {
        between(rest, there, self.share)
    }

    pub fn watcher(&self) -> impl IntoElement {
        let seen = self.seen.clone();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_: Bounds<Pixels>, hitbox, window, cx| watch(hitbox, seen, window, cx),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

fn is_over(
    hitbox: &Hitbox,
    window: &Window,
    cx: &App,
) -> bool {
    hitbox.is_hovered(window) && !cx.has_active_drag()
}

fn watch(
    hitbox: Hitbox,
    seen: Entity<PointerSeen>,
    window: &mut Window,
    cx: &mut App,
) {
    let before = *seen.read(cx);
    let now = before.when_painted(is_over(&hitbox, window, cx));
    if before != now {
        let seen = seen.clone();
        window.defer(cx, move |_, cx| see(&seen, now, cx));
    }
    let leaving = seen.clone();
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture {
            see(&seen, PointerSeen::moved(is_over(&hitbox, window, cx)), cx);
        }
    });
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture {
            see(&leaving, PointerSeen::OutOfTheWindow, cx);
        }
    });
}

fn see(
    seen: &Entity<PointerSeen>,
    now: PointerSeen,
    cx: &mut App,
) {
    seen.update(cx, |seen, cx| {
        if *seen != now {
            *seen = now;
            cx.notify();
        }
    });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{div, point, px, Context, Modifiers, Render, TestAppContext, VisualTestContext};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;

    const SIDE: f32 = 40.0;
    const HALF: Duration = Duration::from_millis(50);

    struct Host {
        share: f32,
        draws: usize,
    }

    impl Render for Host {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let id = ElementId::from("button");
            let over = PointerGlide::over(&id, Pace::ROW_HOVER, window, cx);
            self.share = over.share;
            self.draws += 1;
            div().relative().size(px(SIDE)).child(over.watcher())
        }
    }

    fn open(
        wanted: WantedMotion,
        cx: &mut TestAppContext,
    ) -> (Entity<Host>, &mut VisualTestContext) {
        cx.update(|cx| wanted.install(cx));
        cx.add_window_view(|_, _| Host {
            share: 0.0,
            draws: 0,
        })
    }

    fn point_at(
        x: f32,
        cx: &mut VisualTestContext,
    ) {
        cx.simulate_mouse_move(point(px(x), px(1.0)), None, Modifiers::none());
    }

    fn share_after(
        span: Duration,
        host: &Entity<Host>,
        cx: &mut VisualTestContext,
    ) -> f32 {
        cx.executor().advance_clock(span);
        host.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        host.read_with(cx, |host, _| host.share)
    }

    #[gpui::test]
    fn the_pointer_eases_in_and_out(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Full, cx);
        point_at(1.0, cx);
        let half = share_after(HALF, &host, cx);
        assert!((half - 0.8024).abs() < 1e-3, "{half}");
        assert_eq!(share_after(HALF, &host, cx), 1.0);
        point_at(2.0 * SIDE, cx);
        let half = share_after(HALF, &host, cx);
        assert!((half - 0.1976).abs() < 1e-3, "{half}");
        assert_eq!(share_after(HALF, &host, cx), 0.0);
    }

    #[gpui::test]
    fn it_is_there_at_once_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Reduced, cx);
        point_at(1.0, cx);
        assert_eq!(host.read_with(cx, |host, _| host.share), 1.0);
    }

    #[gpui::test]
    fn a_pointer_at_rest_draws_nothing_again(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Full, cx);
        point_at(1.0, cx);
        share_after(2 * HALF, &host, cx);
        let drawn = host.read_with(cx, |host, _| host.draws);
        point_at(2.0, cx);
        cx.run_until_parked();
        assert_eq!(host.read_with(cx, |host, _| host.draws), drawn);
    }

    #[gpui::test]
    fn a_pointer_that_leaves_the_window_leaves_the_control(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Reduced, cx);
        point_at(1.0, cx);
        cx.simulate_event(MouseExitEvent {
            position: point(px(1.0), px(1.0)),
            pressed_button: None,
            modifiers: Modifiers::none(),
        });
        host.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(host.read_with(cx, |host, _| host.share), 0.0);
    }
}
