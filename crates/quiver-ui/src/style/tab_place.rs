pub(crate) mod came_from;
pub(crate) mod keeps_place;
pub(crate) mod kept;
pub(crate) mod keyboard_holder;
pub(crate) mod place_node;
pub(crate) mod places;

use gpui::{Context, FocusHandle, FocusOutEvent, Subscription, WeakFocusHandle, Window};

use self::places::{is_a_wider_place, register};

pub struct TabPlace {
    around: FocusHandle,
    holder: FocusHandle,
    is_drawn: bool,
    had_the_keyboard: Option<WeakFocusHandle>,
    _losing: Subscription,
}

impl TabPlace {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let around = cx.focus_handle();
        register(cx.weak_entity(), window, cx);
        let losing = cx.on_focus_out(&around, window, Self::left);
        Self {
            around,
            holder: cx.focus_handle().tab_stop(false),
            is_drawn: false,
            had_the_keyboard: None,
            _losing: losing,
        }
    }

    pub fn begin_frame(&mut self) {
        self.is_drawn = false;
    }

    pub fn record_drawing(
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
        if self.around.contains_focused(window, cx) {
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
        let is_there = |blurred: &FocusHandle| self.around.contains(blurred, window);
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
        let is_wider = |focused: &FocusHandle| is_a_wider_place(focused, &self.around, window, cx);
        let is_free = focused == blurred || focused.as_ref().is_some_and(is_wider);
        if is_free && self.is_drawn {
            window.focus(&self.holder);
        }
    }
}
