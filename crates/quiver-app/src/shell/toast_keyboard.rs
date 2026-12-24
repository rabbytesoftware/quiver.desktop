use gpui::{App, FocusHandle, Window};

use crate::model::ToastLifetime;

pub(super) struct ToastKeyboard {
    pub close: FocusHandle,
    came_from: Option<FocusHandle>,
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
            self.came_from = window.focused(cx);
            return;
        }
        if shown == Some(ToastLifetime::Pinned) {
            return;
        }
        let back_to = self.came_from.take();
        window.defer(cx, move |window, _| match back_to {
            Some(before) => window.focus(&before),
            None => window.blur(),
        });
    }
}
