use gpui::{App, FocusHandle, Window};

use crate::keyboard::drawn_controls::give_the_keyboard;
use crate::keyboard::keyboard_place::KeyboardPlace;

pub(crate) struct OpenModal {
    pub popup: FocusHandle,
    pub first: Option<FocusHandle>,
    pub left_at: Option<KeyboardPlace>,
}

impl OpenModal {
    pub(crate) fn has_the_keyboard(
        &self,
        window: &Window,
        cx: &App,
    ) -> bool {
        self.popup.contains_focused(window, cx)
    }

    pub(crate) fn take_the_keyboard(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) {
        let left_at = self.left_at.take();
        if let Some(place) = left_at.filter(|place| !place.control.is_focused(window)) {
            return give_the_keyboard(place, window, cx);
        }
        window.focus(self.first.as_ref().unwrap_or(&self.popup));
    }
}
