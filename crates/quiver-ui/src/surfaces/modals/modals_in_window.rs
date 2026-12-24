use gpui::{App, FocusHandle, WeakFocusHandle, Window};

use crate::surfaces::modals::open_modal::OpenModal;

#[derive(Default)]
pub(crate) struct ModalsInWindow {
    pub this_frame: Vec<OpenModal>,
    last_frame: Vec<OpenModal>,
    before: Option<WeakFocusHandle>,
}

impl ModalsInWindow {
    pub(crate) fn opened_from(focused: Option<FocusHandle>) -> Self {
        Self {
            before: focused.map(|focused| focused.downgrade()),
            ..Self::default()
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
        match self.before.and_then(|before| before.upgrade()) {
            Some(before) => window.focus(&before),
            None => window.blur(),
        }
    }
}
