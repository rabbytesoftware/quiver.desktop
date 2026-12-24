use gpui::{App, FocusHandle, Global, WeakFocusHandle, Window};

pub(crate) struct HeldPlace(WeakFocusHandle);

impl Global for HeldPlace {}

impl HeldPlace {
    pub fn offer(
        place: &FocusHandle,
        cx: &mut App,
    ) {
        cx.set_global(Self(place.downgrade()));
    }

    pub fn pass_to(
        control: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let offered = cx.try_global::<Self>().and_then(|held| held.0.upgrade());
        let Some(place) = offered else {
            return;
        };
        if place.is_focused(window) && place.contains(control, window) {
            cx.remove_global::<Self>();
            window.focus(control);
        }
    }
}
