use gpui::{App, FocusHandle, Window};

use crate::model::ToastLifetime;

pub(super) struct ToastKeyboard {
    pub close: FocusHandle,
    came_from: Option<FocusHandle>,
    in_dialog: Option<FocusHandle>,
}

impl ToastKeyboard {
    pub fn new(cx: &App) -> Self {
        Self {
            close: cx.focus_handle().tab_stop(true),
            came_from: None,
            in_dialog: None,
        }
    }

    pub fn leave_it_to_the_dialog(
        &mut self,
        window: &Window,
        cx: &App,
    ) {
        self.in_dialog = window.focused(cx);
    }

    pub fn follow(
        &mut self,
        shown: Option<ToastLifetime>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.close.is_focused(window) {
            return self.note(window.focused(cx));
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

    fn note(
        &mut self,
        focused: Option<FocusHandle>,
    ) {
        let is_left_by_a_dialog = focused.is_some() && focused == self.in_dialog;
        if is_left_by_a_dialog {
            return;
        }
        self.in_dialog = None;
        self.came_from = focused;
    }
}
