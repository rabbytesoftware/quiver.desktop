pub(crate) mod keeps_place;

use gpui::{App, FocusHandle, FocusOutEvent, Subscription, Window};

pub(crate) struct TabPlace {
    pub focus: FocusHandle,
    _losing: Subscription,
}

impl TabPlace {
    pub fn new(
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let focus = cx.focus_handle().tab_stop(false);
        let place = focus.clone();
        let losing = window.on_focus_out(&focus, cx, move |event, window, cx| {
            if is_lost(&place, &event, window, cx) {
                window.focus(&place);
            }
        });
        Self {
            focus,
            _losing: losing,
        }
    }
}

fn is_lost(
    place: &FocusHandle,
    event: &FocusOutEvent,
    window: &Window,
    cx: &App,
) -> bool {
    let focused = window.focused(cx);
    let is_in_a_wider_place = focused
        .as_ref()
        .is_some_and(|focused| focused.contains(place, window));
    let went_nowhere = focused == event.blurred.upgrade();
    is_in_a_wider_place || (went_nowhere && !place.contains_focused(window, cx))
}
