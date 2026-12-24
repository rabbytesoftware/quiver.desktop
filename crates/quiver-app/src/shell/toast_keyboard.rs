use gpui::{App, FocusHandle, Window};
use quiver_ui::KeyboardPlace;

use crate::model::ToastLifetime;

pub(super) struct ToastKeyboard {
    pub close: FocusHandle,
    came_from: Option<KeyboardPlace>,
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
            self.came_from = KeyboardPlace::now(window, cx);
            return;
        }
        if shown == Some(ToastLifetime::Pinned) {
            return;
        }
        let back_to = self.came_from.take();
        window.defer(cx, move |window, cx| match back_to {
            Some(before) => before.take_the_keyboard(window, cx),
            None => window.blur(),
        });
    }
}
