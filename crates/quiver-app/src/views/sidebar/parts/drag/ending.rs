use gpui::prelude::*;
use gpui::{
    canvas, App, Context, Entity, KeystrokeEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Subscription, Window,
};

use crate::views::carried_arrow::CarriedArrow;
use crate::views::sidebar::Sidebar;

const LEAVES: &str = "escape";

pub(in crate::views::sidebar) fn end_listener(sidebar: Entity<Sidebar>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            listen_for_release(sidebar.clone(), window);
            listen_for_a_lost_release(sidebar.clone(), window);
            listen_for_another_button(sidebar, window);
        },
    )
    .absolute()
    .size_0()
}

fn listen_for_release(
    sidebar: Entity<Sidebar>,
    window: &mut Window,
) {
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx: &mut App| {
        if !phase.capture() || event.button != MouseButton::Left {
            return;
        }
        let sidebar = sidebar.clone();
        cx.defer(move |cx| sidebar.update(cx, Sidebar::end_drag));
    });
}

fn listen_for_a_lost_release(
    sidebar: Entity<Sidebar>,
    window: &mut Window,
) {
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx: &mut App| {
        if !phase.capture() || event.pressed_button.is_some() {
            return;
        }
        if is_dragging(&sidebar, cx) {
            cx.stop_active_drag(window);
            sidebar.update(cx, Sidebar::end_drag);
        }
    });
}

fn listen_for_another_button(
    sidebar: Entity<Sidebar>,
    window: &mut Window,
) {
    let let_go = sidebar.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx: &mut App| {
        if !phase.capture() {
            return;
        }
        sidebar.update(cx, |sidebar, _| sidebar.forget_release_of(event.button));
        if event.button == MouseButton::Left || !is_dragging(&sidebar, cx) {
            return;
        }
        cx.stop_active_drag(window);
        sidebar.update(cx, |sidebar, cx| sidebar.end_drag_with(event.button, cx));
        cx.stop_propagation();
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx: &mut App| {
        if !phase.capture() || let_go.read(cx).drag.ended_with != Some(event.button) {
            return;
        }
        let_go.update(cx, |sidebar, _| sidebar.forget_release_of(event.button));
        cx.stop_propagation();
    });
}

fn is_dragging(
    sidebar: &Entity<Sidebar>,
    cx: &App,
) -> bool {
    sidebar.read(cx).drag.is_held() || CarriedArrow::is_any_lifted(cx)
}

pub(super) fn escape_listener(cx: &mut Context<Sidebar>) -> Subscription {
    let sidebar = cx.weak_entity();
    cx.intercept_keystrokes(move |event: &KeystrokeEvent, window, cx| {
        let Some(sidebar) = sidebar.upgrade() else {
            return;
        };
        if event.keystroke.key != LEAVES || !is_dragging(&sidebar, cx) {
            return;
        }
        cx.stop_active_drag(window);
        sidebar.update(cx, Sidebar::end_drag);
        cx.stop_propagation();
    })
}

impl Sidebar {
    fn forget_release_of(
        &mut self,
        button: MouseButton,
    ) {
        self.drag.ended_with.take_if(|ended| *ended == button);
    }

    fn end_drag_with(
        &mut self,
        button: MouseButton,
        cx: &mut Context<Self>,
    ) {
        self.drag.ended_with = Some(button);
        self.end_drag(cx);
    }

    fn end_drag(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.drag.held.take().is_some() {
            cx.notify();
        }
    }

    pub(in crate::views::sidebar) fn stop_drag(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if !self.drag.is_held() {
            return;
        }
        self.end_drag(cx);
        let window = self.drag.window;
        cx.defer(move |cx| {
            let stopped = window.update(cx, |_, window, cx| cx.stop_active_drag(window));
            if stopped.is_err() {
                log::debug!("the window closed during a drag");
            }
        });
    }
}
