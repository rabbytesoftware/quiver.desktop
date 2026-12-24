pub(crate) mod held_place;
pub(crate) mod keeps_place;

use gpui::{Context, FocusHandle, FocusOutEvent, Subscription, WeakFocusHandle, Window};

use self::held_place::HeldPlace;

pub(crate) struct TabPlace {
    focus: FocusHandle,
    is_drawn: bool,
    had_the_keyboard: Option<WeakFocusHandle>,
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
            is_drawn: false,
            had_the_keyboard: None,
            _losing: losing,
        }
    }

    pub fn begin_frame(&mut self) -> FocusHandle {
        self.is_drawn = false;
        self.focus.clone()
    }

    pub fn is_drawn_in(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.is_drawn = true;
        if !window.is_window_active() {
            return;
        }
        if let Some(blurred) = self.had_the_keyboard.take() {
            cx.defer_in(window, |place, window, cx| {
                place.left(FocusOutEvent { blurred }, window, cx);
            });
        }
    }

    fn left(
        &mut self,
        event: FocusOutEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let blurred = event.blurred.upgrade();
        if window.focused(cx) != blurred {
            return;
        }
        let is_there = |blurred: &FocusHandle| self.focus.contains(blurred, window);
        if !blurred.as_ref().is_some_and(is_there) {
            return cx.defer_in(window, move |place, window, cx| {
                place.take_from(blurred, window, cx);
            });
        }
        if !window.is_window_active() {
            self.had_the_keyboard = Some(event.blurred);
        }
    }

    fn take_from(
        &mut self,
        blurred: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focused = window.focused(cx);
        let is_in_a_wider_place = focused
            .as_ref()
            .is_some_and(|focused| focused.contains(&self.focus, window));
        let is_free = focused == blurred || is_in_a_wider_place;
        if is_free && self.is_drawn {
            window.focus(&self.focus);
            cx.defer_in(window, |place, window, cx| place.pass_on(window, cx));
        }
    }

    fn pass_on(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focus.is_focused(window) {
            return;
        }
        window.focus_next();
        if !self.focus.contains_focused(window, cx) {
            window.focus(&self.focus);
            HeldPlace::offer(&self.focus, cx);
        }
    }
}
