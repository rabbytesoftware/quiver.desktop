use gpui::{App, FocusHandle, Window};

#[derive(Default)]
pub(crate) struct BorrowedKeyboard {
    came_from: Option<FocusHandle>,
    left_at: Option<FocusHandle>,
}

impl BorrowedKeyboard {
    pub(crate) fn from_the_page(
        window: &Window,
        cx: &App,
    ) -> Self {
        Self {
            came_from: window.focused(cx),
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
        cx: &App,
    ) {
        if window.focused(cx) != self.left_at {
            return;
        }
        match self.came_from {
            Some(before) => window.focus(&before),
            None => window.blur(),
        }
    }
}
