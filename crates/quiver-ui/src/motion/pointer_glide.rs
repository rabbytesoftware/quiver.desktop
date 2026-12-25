use gpui::prelude::*;
use gpui::{
    canvas, App, Bounds, DispatchPhase, ElementId, Entity, Hitbox, HitboxBehavior, Hsla,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Window,
};

use crate::motion::eased_color::between;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::style::ids::child_id;

const AWAY: f32 = 0.0;
const THERE: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sign {
    Over,
    Held,
}

pub struct PointerGlide {
    sign: Sign,
    is_seen: Entity<bool>,
    share: f32,
}

impl PointerGlide {
    pub fn over(
        id: &ElementId,
        pace: Pace,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self::of(Sign::Over, child_id(id, "over"), pace, window, cx)
    }

    pub fn held(
        id: &ElementId,
        pace: Pace,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self::of(Sign::Held, child_id(id, "held"), pace, window, cx)
    }

    fn of(
        sign: Sign,
        id: ElementId,
        pace: Pace,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let is_seen = window.use_keyed_state(id.clone(), cx, |_, _| false);
        let target = match *is_seen.read(cx) {
            true => THERE,
            false => AWAY,
        };
        let share = glided(child_id(&id, "glide"), target, pace, window, cx);
        Self {
            sign,
            is_seen,
            share,
        }
    }

    pub fn is_there(
        &self,
        cx: &App,
    ) -> bool {
        *self.is_seen.read(cx)
    }

    pub fn share(&self) -> f32 {
        self.share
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
        let (sign, is_seen) = (self.sign, self.is_seen.clone());
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_: Bounds<Pixels>, hitbox, window, cx| match sign {
                Sign::Over => watch_over(hitbox, is_seen, window, cx),
                Sign::Held => watch_held(hitbox, is_seen, window),
            },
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

fn watch_over(
    hitbox: Hitbox,
    is_seen: Entity<bool>,
    window: &mut Window,
    cx: &mut App,
) {
    let now = is_over(&hitbox, window, cx);
    if *is_seen.read(cx) != now {
        let is_seen = is_seen.clone();
        window.defer(cx, move |_, cx| see(&is_seen, now, cx));
    }
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture {
            see(&is_seen, is_over(&hitbox, window, cx), cx);
        }
    });
}

fn watch_held(
    hitbox: Hitbox,
    is_seen: Entity<bool>,
    window: &mut Window,
) {
    let let_go = is_seen.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        let is_pressed = event.button == MouseButton::Left && hitbox.is_hovered(window);
        if phase == DispatchPhase::Capture && is_pressed {
            see(&is_seen, true, cx);
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture {
            see(&let_go, false, cx);
        }
    });
}

fn see(
    is_seen: &Entity<bool>,
    now: bool,
    cx: &mut App,
) {
    is_seen.update(cx, |is_seen, cx| {
        if *is_seen != now {
            *is_seen = now;
            cx.notify();
        }
    });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{
        div, point, px, Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext,
    };

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;

    const SIDE: f32 = 40.0;
    const HALF: Duration = Duration::from_millis(50);

    struct Host {
        shares: [f32; 2],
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
            let held = PointerGlide::held(&id, Pace::PRESS, window, cx);
            self.shares = [over.share(), held.share()];
            self.draws += 1;
            div()
                .relative()
                .size(px(SIDE))
                .child(over.watcher())
                .child(held.watcher())
        }
    }

    fn open(
        wanted: WantedMotion,
        cx: &mut TestAppContext,
    ) -> (Entity<Host>, &mut VisualTestContext) {
        cx.update(|cx| wanted.install(cx));
        cx.add_window_view(|_, _| Host {
            shares: [0.0; 2],
            draws: 0,
        })
    }

    fn point_at(
        x: f32,
        cx: &mut VisualTestContext,
    ) {
        cx.simulate_mouse_move(point(px(x), px(1.0)), None, Modifiers::none());
    }

    fn shares_after(
        span: Duration,
        host: &Entity<Host>,
        cx: &mut VisualTestContext,
    ) -> [f32; 2] {
        cx.executor().advance_clock(span);
        host.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        host.read_with(cx, |host, _| host.shares)
    }

    #[gpui::test]
    fn the_pointer_eases_in_and_out(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Full, cx);
        point_at(1.0, cx);
        let [half, _] = shares_after(HALF, &host, cx);
        assert!((half - 0.8024).abs() < 1e-3, "{half}");
        assert_eq!(shares_after(HALF, &host, cx), [1.0, 0.0]);
        point_at(2.0 * SIDE, cx);
        let [half, _] = shares_after(HALF, &host, cx);
        assert!((half - 0.1976).abs() < 1e-3, "{half}");
        assert_eq!(shares_after(HALF, &host, cx), [0.0, 0.0]);
    }

    #[gpui::test]
    fn a_press_lasts_until_the_button_is_let_go_anywhere(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Full, cx);
        let at = |x: f32| point(px(x), px(1.0));
        cx.simulate_mouse_down(at(1.0), MouseButton::Left, Modifiers::none());
        assert_eq!(shares_after(2 * HALF, &host, cx)[1], 1.0);
        cx.simulate_mouse_up(at(2.0 * SIDE), MouseButton::Left, Modifiers::none());
        assert_eq!(shares_after(2 * HALF, &host, cx)[1], 0.0);
    }

    #[gpui::test]
    fn it_is_there_at_once_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Reduced, cx);
        point_at(1.0, cx);
        assert_eq!(host.read_with(cx, |host, _| host.shares), [1.0, 0.0]);
    }

    #[gpui::test]
    fn a_pointer_at_rest_draws_nothing_again(cx: &mut TestAppContext) {
        let (host, cx) = open(WantedMotion::Full, cx);
        point_at(1.0, cx);
        shares_after(2 * HALF, &host, cx);
        let drawn = host.read_with(cx, |host, _| host.draws);
        point_at(2.0, cx);
        cx.run_until_parked();
        assert_eq!(host.read_with(cx, |host, _| host.draws), drawn);
    }
}
