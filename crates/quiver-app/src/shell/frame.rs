use gpui::prelude::*;
use gpui::{
    div, AnyView, Context, DragMoveEvent, KeyDownEvent, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Window,
};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::shell::{PeekZone, SidebarPresence};
use quiver_state::sidebar::{KeyStep, ResizeDrag, ResizeKey};
use quiver_ui::{AppFrame, SidebarDrag, SidebarGrip, SidebarPlace};

use super::painted_side::painted;
use super::AppShell;

fn place_of(sidebar: SidebarPresence) -> SidebarPlace {
    match sidebar {
        SidebarPresence::Docked => SidebarPlace::Docked,
        SidebarPresence::Hidden => SidebarPlace::Hidden,
        SidebarPresence::Peeking => SidebarPlace::Peeking,
    }
}

fn number(length: Pixels) -> f64 {
    f64::from(f32::from(length))
}

impl AppShell {
    pub(super) fn frame(
        &self,
        page: AnyView,
        window: &Window,
        cx: &Context<Self>,
    ) -> AppFrame {
        let shell = self.app.read(cx).shell;
        let width = shell.shown_width(number(window.viewport_size().width)) as f32;
        let page = div()
            .size_full()
            .capture_any_mouse_down(cx.listener(Self::page_touched))
            .child(self.page_column(page, cx));
        AppFrame::new("frame", width, self.sidebar.clone(), self.grip(cx), page)
            .side(painted(shell.sidebar_side))
            .place(place_of(shell.sidebar))
    }

    fn grip(
        &self,
        cx: &Context<Self>,
    ) -> SidebarGrip {
        SidebarGrip::new(
            "sidebar.resize",
            self.app.read(cx).t(keys::RESIZE),
            cx.listener(Self::take_grip),
            cx.listener(Self::resize_by_key),
        )
    }

    fn page_touched(
        &mut self,
        _: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.app.update(cx, |app, cx| app.page_touched(cx));
    }

    pub(super) fn follow_pointer(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.resizing.is_some() {
            return;
        }
        let viewport = window.viewport_size();
        let shell = self.app.read(cx).shell;
        let zone = PeekZone {
            window_width: number(viewport.width),
            window_height: number(viewport.height),
            card_width: shell.shown_width(number(viewport.width)),
            side: shell.sidebar_side,
        };
        let at = (number(event.position.x), number(event.position.y));
        self.app.update(cx, |app, cx| app.pointer_at(&zone, at, cx));
    }

    fn take_grip(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shell = self.app.read(cx).shell;
        let window_width = number(window.viewport_size().width);
        self.resizing = Some(ResizeDrag {
            start_width: shell.shown_width(window_width),
            press_x: number(event.position.x),
            side: shell.sidebar_side,
            window_width,
        });
    }

    pub(super) fn resize(
        &mut self,
        event: &DragMoveEvent<SidebarDrag>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.resizing else {
            return;
        };
        let width = drag.width_at(number(event.event.position.x));
        self.app.update(cx, |app, cx| app.resize_sidebar(width, cx));
    }

    pub(super) fn let_go(
        &mut self,
        _: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.resizing.take().is_some() {
            self.app.read(cx).save_sidebar();
        }
    }

    fn resize_by_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(key) = ResizeKey::read(&event.keystroke.key) else {
            return;
        };
        let step = match event.keystroke.modifiers.shift {
            true => KeyStep::Coarse,
            false => KeyStep::Fine,
        };
        let window_width = number(window.viewport_size().width);
        self.app.update(cx, |app, cx| {
            app.resize_sidebar(key.width_after(step, &app.shell, window_width), cx);
            app.save_sidebar();
        });
    }
}
