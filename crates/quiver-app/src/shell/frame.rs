use gpui::prelude::*;
use gpui::{
    div, px, AnyView, Context, DragMoveEvent, KeyDownEvent, MouseDownEvent, MouseUpEvent, Pixels,
    Window,
};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::shell::{KeyboardPlace, SidebarPresence, CARD_INSET};
use quiver_state::sidebar::{KeyStep, ResizeDrag, ResizeKey};
use quiver_ui::{
    overview_opening, page_corners, AppFrame, SidebarDrag, SidebarGrip, SidebarMeasure,
    SidebarPlace,
};

use super::painted_side::painted;
use super::AppShell;
use crate::model::AppModel;

fn place_of(sidebar: SidebarPresence) -> SidebarPlace {
    match sidebar {
        SidebarPresence::Docked => SidebarPlace::Docked,
        SidebarPresence::Hidden => SidebarPlace::Hidden,
        SidebarPresence::Peeking => SidebarPlace::Peeking,
    }
}

pub(super) fn number(length: Pixels) -> f64 {
    f64::from(f32::from(length))
}

pub fn top_corners(app: &AppModel) -> (Pixels, Pixels) {
    if app.titlebar_inset() > 0.0 {
        return (px(0.0), px(0.0));
    }
    let corners = page_corners(painted(app.shell.sidebar_side), place_of(app.shell.sidebar));
    (corners.top_left, corners.top_right)
}

impl AppShell {
    pub(super) fn frame(
        &self,
        page: AnyView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AppFrame {
        let app = self.app.read(cx);
        let (shell, overview) = (app.shell, app.overview);
        let opening = overview_opening("overview", overview.is_open(), window, cx);
        let measure = SidebarMeasure {
            width: shell.shown_width(number(window.viewport_size().width)) as f32,
            inset: CARD_INSET as f32,
        };
        let sidebar = div()
            .size_full()
            .track_focus(&self.sidebar_focus)
            .child(self.sidebar.clone());
        let page = div()
            .size_full()
            .capture_any_mouse_down(cx.listener(Self::page_touched))
            .child(self.page_column(page, window, cx));
        AppFrame::new("frame", measure, sidebar, self.grip(cx), page)
            .side(painted(shell.sidebar_side))
            .place(place_of(shell.sidebar))
            .rail(self.rail.clone(), opening)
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
        .still(!self.app.read(cx).first_launch.is_over())
    }

    fn page_touched(
        &mut self,
        _: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.keyboard(window, cx) == KeyboardPlace::InSidebar {
            window.blur();
        }
        self.app.update(cx, |app, cx| app.page_touched(cx));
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

#[cfg(test)]
mod tests;
