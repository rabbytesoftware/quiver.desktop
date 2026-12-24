use gpui::FocusHandle;

use crate::keyboard::keyboard_place::KeyboardPlace;

#[derive(Default)]
pub(crate) struct WindowKeyboard {
    pub drawn_so_far: Vec<FocusHandle>,
    pub place: Option<KeyboardPlace>,
    pub key_went_down_on: Option<FocusHandle>,
}
