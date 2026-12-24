use gpui::{App, FocusHandle, Window};

use crate::keyboard::keyboard_place::KeyboardPlace;

pub fn focus_next(
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(before) = before_what_is_gone(window, cx) {
        window.focus(&before);
    }
    window.focus_next();
}

pub fn focus_previous(
    window: &mut Window,
    cx: &mut App,
) {
    match before_what_is_gone(window, cx) {
        Some(before) => window.focus(&before),
        None => window.focus_prev(),
    }
}

fn before_what_is_gone(
    window: &mut Window,
    cx: &App,
) -> Option<FocusHandle> {
    let place = KeyboardPlace::now(window, cx)?;
    if !place.is_gone(window, cx) {
        return None;
    }
    place.last_before_that_is_there(window, cx).cloned()
}
