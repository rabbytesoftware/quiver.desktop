use gpui::{App, FocusHandle, Window};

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

    pub(crate) fn goes_on_from(
        &mut self,
        before: &Self,
    ) {
        if self.first == before.first {
            self.left_at = before.left_at.clone();
        }
    }

    pub(crate) fn take_the_keyboard(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(place) = self.left_at.clone() else {
            return window.focus(self.first.as_ref().unwrap_or(&self.popup));
        };
        let is_gone = place.control.is_focused(window);
        let place = match is_gone {
            true => place.held_by(self.popup.clone()),
            false => place,
        };
        place.take_the_keyboard(window, cx);
    }
}
