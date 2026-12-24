use gpui::{App, FocusHandle, Window};

use crate::keyboard::keyboards::{keyboard_of, keyboard_to_change};

#[derive(Clone)]
pub struct KeyboardPlace {
    pub(crate) control: FocusHandle,
    before: Vec<FocusHandle>,
}

impl KeyboardPlace {
    pub fn now(
        window: &Window,
        cx: &App,
    ) -> Option<Self> {
        let control = window.focused(cx)?;
        let known = keyboard_of(window, cx).and_then(|keyboard| keyboard.place.as_ref());
        let known = known.filter(|place| place.control == control).cloned();
        Some(known.unwrap_or_else(|| Self::behind(Vec::new(), control)))
    }

    pub(crate) fn behind(
        before: Vec<FocusHandle>,
        control: FocusHandle,
    ) -> Self {
        Self { control, before }
    }

    pub(crate) fn held_by(
        self,
        container: FocusHandle,
    ) -> Self {
        Self::behind(self.before, container)
    }

    pub fn take_the_keyboard(
        self,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.focus(&self.control);
        keyboard_to_change(window, cx).place = Some(self);
    }

    pub(crate) fn last_before_that_is_there(
        &self,
        window: &mut Window,
        cx: &App,
    ) -> Option<&FocusHandle> {
        let mut nearest_first = self.before.iter().rev();
        nearest_first.find(|control| is_a_tab_stop(control, window, cx))
    }

    pub(crate) fn is_gone(
        &self,
        window: &mut Window,
        cx: &App,
    ) -> bool {
        !is_a_tab_stop(&self.control, window, cx)
    }
}

fn is_a_tab_stop(
    control: &FocusHandle,
    window: &mut Window,
    cx: &App,
) -> bool {
    let focused = window.focused(cx);
    window.focus(control);
    window.focus_next();
    window.focus_prev();
    let came_back = control.is_focused(window);
    match focused {
        Some(focused) => window.focus(&focused),
        None => window.blur(),
    }
    came_back
}
