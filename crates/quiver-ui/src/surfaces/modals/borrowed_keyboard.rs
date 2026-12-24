use gpui::{App, FocusHandle, Window};

use crate::keyboard::drawn_controls::{give_the_keyboard, place_of};
use crate::keyboard::keyboard_place::KeyboardPlace;

#[derive(Default)]
pub(crate) struct BorrowedKeyboard {
    came_from: Option<KeyboardPlace>,
    left_at: Option<FocusHandle>,
}

impl BorrowedKeyboard {
    pub(crate) fn from_the_page(
        window: &Window,
        cx: &App,
    ) -> Self {
        Self {
            came_from: window
                .focused(cx)
                .map(|focused| place_of(focused, window, cx)),
            left_at: None,
        }
    }

    pub(crate) fn record_where_it_is(
        &mut self,
        place: Option<FocusHandle>,
    ) {
        self.left_at = place;
    }

    pub(crate) fn give_back(
        self,
        window: &mut Window,
        cx: &mut App,
    ) {
        if window.focused(cx) != self.left_at {
            return;
        }
        match self.came_from {
            Some(before) => give_the_keyboard(before, window, cx),
            None => window.blur(),
        }
    }
}
