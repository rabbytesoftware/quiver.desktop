pub(crate) mod came_from;
pub(crate) mod keeps_place;
pub(crate) mod places;

use gpui::{Context, FocusHandle, FocusOutEvent, Subscription, WeakFocusHandle, Window};

use self::places::register;

pub struct TabPlace {
    focus: FocusHandle,
    is_drawn: bool,
    had_the_keyboard: Option<WeakFocusHandle>,
    _losing: Subscription,
}

impl TabPlace {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle().tab_stop(false);
        register(cx.weak_entity(), window, cx);
        let losing = cx.on_focus_out(&focus, window, Self::left);
        Self {
            focus,
            is_drawn: false,
            had_the_keyboard: None,
            _losing: losing,
        }
    }

    pub(crate) fn if_drawn(&self) -> Option<FocusHandle> {
        self.is_drawn.then(|| self.focus.clone())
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
            return cx.defer_in(window, |place, window, cx| place.remember(window, cx));
        }
        if let Some(blurred) = self.had_the_keyboard.take() {
            cx.defer_in(window, |place, window, cx| {
                place.left(FocusOutEvent { blurred }, window, cx);
            });
        }
    }

    fn remember(
        &mut self,
        window: &Window,
        cx: &Context<Self>,
    ) {
        if self.focus.contains_focused(window, cx) {
            let focused = window.focused(cx);
            self.had_the_keyboard = focused.map(|focused| focused.downgrade());
        }
    }

    fn left(
        &mut self,
        event: FocusOutEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let blurred = event.blurred.upgrade();
        let is_there = |blurred: &FocusHandle| self.focus.contains(blurred, window);
        let is_named = window.focused(cx) != blurred;
        if is_named || blurred.as_ref().is_some_and(is_there) {
            return;
        }
        cx.defer_in(window, move |place, window, cx| {
            place.take_from(blurred, window, cx);
        });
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
        }
    }
}
