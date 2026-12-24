use gpui::{App, FocusHandle, Window};

#[derive(Clone)]
pub(crate) struct OpenModal {
    pub popup: FocusHandle,
    first: Option<FocusHandle>,
    left_at: Option<FocusHandle>,
    tried: Vec<FocusHandle>,
}

impl OpenModal {
    pub(crate) fn new(
        popup: FocusHandle,
        first: Option<FocusHandle>,
    ) -> Self {
        Self {
            popup,
            first,
            left_at: None,
            tried: Vec::new(),
        }
    }

    pub(crate) fn remember(
        &mut self,
        before: &Self,
    ) {
        self.left_at.clone_from(&before.left_at);
        self.tried.clone_from(&before.tried);
    }

    pub(crate) fn take_the_keyboard(
        &mut self,
        window: &mut Window,
        cx: &App,
    ) {
        if self.popup.contains_focused(window, cx) {
            self.left_at = window.focused(cx);
            self.tried.clear();
            return;
        }
        let fields = [self.left_at.take(), self.first.clone()];
        let is_worth_a_try =
            |field: &FocusHandle| !field.is_focused(window) && !self.tried.contains(field);
        let field = fields.into_iter().flatten().find(is_worth_a_try);
        let field = field.unwrap_or_else(|| self.popup.clone());
        window.focus(&field);
        self.tried.push(field);
    }

    pub(crate) fn had_the_keyboard(
        &self,
        window: &Window,
    ) -> bool {
        let mut held = self.left_at.iter().chain(&self.tried);
        held.any(|field| field.is_focused(window))
    }
}
