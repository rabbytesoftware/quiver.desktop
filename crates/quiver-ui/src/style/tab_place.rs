pub(crate) mod keeps_place;

use gpui::{Context, FocusHandle, FocusOutEvent, Subscription, Window};

pub(crate) struct TabPlace {
    pub focus: FocusHandle,
    _losing: Subscription,
}

impl TabPlace {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle().tab_stop(false);
        let losing = cx.on_focus_out(&focus, window, Self::left);
        Self {
            focus,
            _losing: losing,
        }
    }

    fn left(
        &mut self,
        event: FocusOutEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let blurred = event.blurred.upgrade();
        let is_named = window.focused(cx) != blurred;
        let is_drawn = |blurred: &FocusHandle| self.focus.contains(blurred, window);
        if is_named || blurred.as_ref().is_some_and(is_drawn) {
            return;
        }
        cx.defer_in(window, move |place, window, cx| {
            place.take_from(blurred, window, cx);
        });
    }

    fn take_from(
        &self,
        blurred: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focused = window.focused(cx);
        let is_in_a_wider_place = focused
            .as_ref()
            .is_some_and(|focused| focused.contains(&self.focus, window));
        let is_free = focused == blurred || is_in_a_wider_place;
        if !is_free || self.first_control(window, cx).is_none() {
            return;
        }
        window.focus(&self.focus);
        cx.defer_in(window, |place, window, cx| place.pass_on(window, cx));
    }

    fn pass_on(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focus.is_focused(window) {
            return;
        }
        if let Some(control) = self.first_control(window, cx) {
            window.focus(&control);
        }
    }

    fn first_control(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<FocusHandle> {
        let before = window.focused(cx);
        window.focus(&self.focus);
        window.focus_next();
        let next = window.focused(cx);
        match before {
            Some(before) => window.focus(&before),
            None => window.blur(),
        }
        next.filter(|next| *next != self.focus && self.focus.contains(next, window))
    }
}
