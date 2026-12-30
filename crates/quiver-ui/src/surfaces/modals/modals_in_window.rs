use gpui::{App, FocusHandle, Window};

use crate::style::tab_place::came_from::CameFrom;
use crate::surfaces::modals::open_modal::OpenModal;

const TOOK_IT_ITSELF: &str =
    "a dialog gave the keyboard to its field before it was drawn: name the field with first_focus";

#[derive(Default)]
pub(crate) struct ModalsInWindow {
    pub this_frame: Vec<OpenModal>,
    last_frame: Vec<OpenModal>,
    before: Option<CameFrom>,
}

impl ModalsInWindow {
    pub(crate) fn opened_from(before: Option<CameFrom>) -> Self {
        Self {
            before,
            ..Self::default()
        }
    }

    pub(crate) fn forget_a_field_of_the_first_one(
        &mut self,
        window: &Window,
    ) {
        if !self.last_frame.is_empty() {
            return;
        }
        let before = self.before.as_ref();
        let is_inside = |modal: &OpenModal| {
            let field = before.and_then(|before| before.control_in(&modal.popup, window));
            field.is_some()
        };
        let is_its_own = self.this_frame.iter().any(is_inside);
        debug_assert!(!is_its_own, "{TOOK_IT_ITSELF}");
        if is_its_own {
            self.before = None;
        }
    }

    pub(crate) fn end_the_frame(&mut self) -> Option<&mut OpenModal> {
        let mut open = std::mem::take(&mut self.this_frame);
        for modal in &mut open {
            let known = self.last_frame.iter();
            if let Some(before) = known.rev().find(|before| before.popup == modal.popup) {
                modal.remember(before);
            }
        }
        self.last_frame = open;
        self.last_frame.last_mut()
    }

    pub(crate) fn have_all_gone_with(
        &self,
        popup: &FocusHandle,
    ) -> bool {
        self.this_frame.is_empty() && self.last_frame.iter().any(|modal| modal.popup == *popup)
    }

    pub(crate) fn give_the_keyboard_back(
        self,
        window: &mut Window,
        cx: &App,
    ) {
        let top = self.last_frame.last();
        let has_moved_on = window.focused(cx).is_some()
            && top.is_some_and(|modal| !modal.had_the_keyboard(window));
        if has_moved_on {
            return;
        }
        let left = self
            .before
            .and_then(|before| before.what_is_left(window, cx));
        match left {
            Some(left) => window.focus(&left),
            None => window.blur(),
        }
    }
}
