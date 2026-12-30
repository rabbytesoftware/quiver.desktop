use gpui::{App, FocusHandle, Window};

use crate::style::tab_place::came_from::CameFrom;

#[derive(Clone)]
pub(crate) struct OpenModal {
    pub popup: FocusHandle,
    first: Option<FocusHandle>,
    left_at: Option<CameFrom>,
    tried: Vec<FocusHandle>,
    is_new_step: bool,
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
            is_new_step: true,
        }
    }

    pub(crate) fn remember(
        &mut self,
        before: &Self,
    ) {
        self.left_at.clone_from(&before.left_at);
        self.tried.clone_from(&before.tried);
        self.is_new_step = before.is_new_step || self.first != before.first;
    }

    pub(crate) fn take_the_keyboard(
        &mut self,
        window: &mut Window,
        cx: &App,
    ) {
        if self.popup.contains_focused(window, cx) {
            self.left_at = CameFrom::now(window, cx);
            self.tried.clear();
            self.is_new_step = false;
            return;
        }
        let fields = self.where_it_goes(window, cx);
        let is_worth_a_try =
            |field: &FocusHandle| !field.is_focused(window) && !self.tried.contains(field);
        let field = fields.into_iter().find(is_worth_a_try);
        let field = field.unwrap_or_else(|| self.popup.clone());
        window.focus(&field);
        self.tried.push(field);
    }

    fn where_it_goes(
        &self,
        window: &Window,
        cx: &App,
    ) -> Vec<FocusHandle> {
        let left_at = self.left_at.as_ref();
        let control = left_at.and_then(|left_at| left_at.control_in(&self.popup, window));
        let first = self.first.clone().filter(|_| self.is_new_step);
        let place = left_at.and_then(|left_at| left_at.place(cx));
        let place = place.filter(|place| self.popup.contains(place, window));
        control.into_iter().chain(first).chain(place).collect()
    }

    pub(crate) fn had_the_keyboard(
        &self,
        window: &Window,
    ) -> bool {
        let left_at = self.left_at.as_ref();
        let left_at = left_at.is_some_and(|left_at| left_at.has_the_keyboard(window));
        left_at || self.tried.iter().any(|field| field.is_focused(window))
    }
}
