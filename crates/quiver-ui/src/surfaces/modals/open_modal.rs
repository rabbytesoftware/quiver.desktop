use gpui::{App, FocusHandle, Window};

pub(crate) struct OpenModal {
    pub popup: FocusHandle,
    pub first: Option<FocusHandle>,
    pub left_at: Option<FocusHandle>,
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
    ) {
        let left_at = self.left_at.take();
        let still_there = left_at.filter(|field| !field.is_focused(window));
        let first = || self.first.clone().unwrap_or_else(|| self.popup.clone());
        window.focus(&still_there.unwrap_or_else(first));
    }
}
