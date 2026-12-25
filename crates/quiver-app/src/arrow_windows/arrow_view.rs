use gpui::prelude::*;
use gpui::{
    canvas, div, px, relative, AnyView, App, Bounds, Context, FocusHandle, Pixels, Render, Window,
};
use quiver_arrow_host::PageBounds;
use quiver_theme::TypeScale;
use quiver_ui::{has_an_alert, is_behind_an_alert, observe_alerts};

use crate::menu::{CloseWindow, FocusPage, ReloadPage, ARROW_WINDOW};
use crate::services::ArrowWindows;
use crate::window::{close_window, ClosedBy, ARROW_HEADER};

pub(super) struct ArrowView {
    arrow: String,
    title: String,
    windows: ArrowWindows,
    header: AnyView,
    focus: FocusHandle,
    has_an_alert: bool,
}

impl ArrowView {
    pub fn new(
        windows: ArrowWindows,
        arrow: String,
        title: String,
        header: AnyView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window);
        cx.observe_window_activation(window, |view, window, cx| {
            let id = window.window_handle().window_id();
            if window.is_window_active() && !has_an_alert(id, cx) {
                view.windows.focus(&view.arrow);
            }
        })
        .detach();
        observe_alerts(window, cx, |view, window, cx| {
            view.follow_alerts(window, cx);
        })
        .detach();
        cx.on_focus_lost(window, |view, window, cx| {
            if is_behind_an_alert(window, cx) {
                return;
            }
            let focus = view.focus.clone();
            window.defer(cx, move |window, _| window.focus(&focus));
        })
        .detach();
        let shown_in = window.window_handle().window_id();
        cx.on_release(move |_, _| crate::e2e_bridge::window_closed(shown_in))
            .detach();
        Self {
            arrow,
            title,
            windows,
            header,
            focus,
            has_an_alert: false,
        }
    }

    fn follow_alerts(
        &mut self,
        window: &Window,
        cx: &App,
    ) {
        let had_an_alert = self.has_an_alert;
        self.has_an_alert = has_an_alert(window.window_handle().window_id(), cx);
        let has_ended = had_an_alert && !self.has_an_alert;
        if has_ended && window.is_window_active() {
            self.windows.focus(&self.arrow);
        }
    }

    fn page(&self) -> impl IntoElement {
        let (windows, arrow) = (self.windows.clone(), self.arrow.clone());
        canvas(
            move |bounds, _, _| windows.set_bounds(&arrow, page_bounds(bounds)),
            |_, (), _, _| {},
        )
        .flex_1()
        .w_full()
    }
}

impl Render for ArrowView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::e2e_bridge::frame_painted(window, &self.title);
        let root = div()
            .track_focus(&self.focus)
            .key_context(ARROW_WINDOW)
            .on_action(|_: &CloseWindow, window, cx| {
                close_window(window, ClosedBy::Person, cx);
            })
            .on_action(
                cx.listener(|shown, _: &ReloadPage, _, _| shown.windows.reload(&shown.arrow)),
            )
            .on_action(cx.listener(|shown, _: &FocusPage, _, _| shown.windows.focus(&shown.arrow)))
            .size_full()
            .line_height(relative(TypeScale::LINE))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(ARROW_HEADER))
                    .w_full()
                    .flex_none()
                    .child(self.header.clone()),
            )
            .child(self.page());
        #[cfg(feature = "e2e-bridge")]
        let root = root.child(crate::e2e_bridge::settle_marker());
        root
    }
}

fn page_bounds(bounds: Bounds<Pixels>) -> PageBounds {
    PageBounds {
        x: bounds.origin.x.into(),
        y: bounds.origin.y.into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}
