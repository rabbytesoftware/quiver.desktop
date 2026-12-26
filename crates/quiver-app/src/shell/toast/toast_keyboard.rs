use gpui::{App, FocusHandle, Window};
use quiver_ui::CameFrom;

use crate::model::ToastLifetime;

pub(in super::super) struct ToastKeyboard {
    pub close: FocusHandle,
    came_from: Option<CameFrom>,
}

impl ToastKeyboard {
    pub fn new(cx: &App) -> Self {
        Self {
            close: cx.focus_handle().tab_stop(true),
            came_from: None,
        }
    }

    pub fn follow(
        &mut self,
        shown: Option<ToastLifetime>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.close.is_focused(window) {
            self.came_from = CameFrom::now(window, cx);
            return;
        }
        if shown == Some(ToastLifetime::Pinned) {
            return;
        }
        let back_to = self.came_from.take();
        window.defer(cx, move |window, cx| match left_of(back_to, window, cx) {
            Some(left) => window.focus(&left),
            None => window.blur(),
        });
    }
}

fn left_of(
    came_from: Option<CameFrom>,
    window: &Window,
    cx: &App,
) -> Option<FocusHandle> {
    came_from?.what_is_left(window, cx)
}
