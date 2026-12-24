use gpui::prelude::*;
use gpui::{
    canvas, App, Context, DispatchPhase, MouseExitEvent, MouseMoveEvent, Pixels, Point, Window,
};
use quiver_state::shell::{KeyboardPlace, PeekZone};
use quiver_ui::has_an_alert;

use super::frame::number;
use super::AppShell;

const OUTSIDE: (f64, f64) = (f64::NEG_INFINITY, f64::NEG_INFINITY);

fn place_of(at: Point<Pixels>) -> (f64, f64) {
    (number(at.x), number(at.y))
}

fn is_seen_leaving(window: &Window) -> bool {
    cfg!(windows) && !window.is_window_hovered()
}

impl AppShell {
    pub(super) fn follow_pointer(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pointer_at(event.position, window, cx);
    }

    pub(super) fn follow_keyboard(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if has_an_alert(window.window_handle().window_id(), cx) {
            return;
        }
        let focused = window.focused(cx);
        if focused == self.focused && !is_seen_leaving(window) {
            return;
        }
        self.focused = focused;
        let shell = cx.entity();
        window.defer(cx, move |window, cx| {
            shell.update(cx, |shell, cx| shell.settle(window, cx));
        });
    }

    pub(super) fn exit_listener(cx: &Context<Self>) -> impl IntoElement {
        let shell = cx.entity();
        let left = move |event: &MouseExitEvent,
                         phase: DispatchPhase,
                         window: &mut Window,
                         cx: &mut App| {
            if phase.bubble() {
                shell.update(cx, |shell, cx| shell.pointer_at(event.position, window, cx));
            }
        };
        let listen = move |_, (), window: &mut Window, _: &mut App| window.on_mouse_event(left);
        canvas(|_, _, _| {}, listen).absolute().size_0()
    }

    pub(super) fn keyboard_place(
        &self,
        window: &Window,
        cx: &App,
    ) -> KeyboardPlace {
        let has_keyboard = self.sidebar.read(cx).has_keyboard(window);
        match has_keyboard || self.sidebar_focus.contains_focused(window, cx) {
            true => KeyboardPlace::InSidebar,
            false => KeyboardPlace::Elsewhere,
        }
    }

    fn pointer_at(
        &mut self,
        at: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.resizing.is_some() {
            return;
        }
        self.look_where_the_keyboard_is(window, cx);
        let keyboard = self.keyboard;
        let zone = self.peek_zone(window, cx);
        self.app.update(cx, |app, cx| {
            app.pointer_at(&zone, place_of(at), keyboard, cx);
        });
    }

    fn settle(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.look_where_the_keyboard_is(window, cx);
        let keyboard = self.keyboard;
        let zone = self.peek_zone(window, cx);
        let at = match is_seen_leaving(window) {
            true => OUTSIDE,
            false => place_of(window.mouse_position()),
        };
        self.app
            .update(cx, |app, cx| app.keyboard_at(&zone, at, keyboard, cx));
    }

    fn look_where_the_keyboard_is(
        &mut self,
        window: &Window,
        cx: &App,
    ) {
        if !has_an_alert(window.window_handle().window_id(), cx) {
            self.keyboard = self.keyboard_place(window, cx);
        }
    }

    fn peek_zone(
        &self,
        window: &Window,
        cx: &App,
    ) -> PeekZone {
        let viewport = window.viewport_size();
        let shell = self.app.read(cx).shell;
        PeekZone {
            window_width: number(viewport.width),
            window_height: number(viewport.height),
            card_width: shell.shown_width(number(viewport.width)),
            side: shell.sidebar_side,
        }
    }
}
