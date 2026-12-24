use std::collections::HashMap;

use gpui::{App, FocusHandle, Global, Window, WindowId};

use crate::keyboard::drawn_control::DrawnControl;
use crate::keyboard::keyboard_place::KeyboardPlace;

#[derive(Default)]
struct DrawnControls {
    being_drawn: HashMap<WindowId, Vec<DrawnControl>>,
    drawn: HashMap<WindowId, Vec<DrawnControl>>,
    followed: HashMap<WindowId, KeyboardPlace>,
}

impl Global for DrawnControls {}

impl DrawnControls {
    fn forget_closed_windows(
        &mut self,
        open: &[WindowId],
    ) {
        self.being_drawn.retain(|id, _| open.contains(id));
        self.drawn.retain(|id, _| open.contains(id));
        self.followed.retain(|id, _| open.contains(id));
    }
}

pub(crate) fn control_drawn(
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let control = DrawnControl {
        focus: focus.clone(),
        view: window.current_view(),
    };
    let controls = cx.default_global::<DrawnControls>();
    let being_drawn = controls.being_drawn.entry(id).or_default();
    being_drawn.push(control);
    if being_drawn.len() == 1 {
        window.defer(cx, frame_drawn);
    }
}

pub(crate) fn frame_drawn(
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let open: Vec<WindowId> = cx.windows().iter().map(|other| other.window_id()).collect();
    let controls = cx.default_global::<DrawnControls>();
    controls.forget_closed_windows(&open);
    let Some(drawn) = controls.being_drawn.remove(&id) else {
        return;
    };
    controls.drawn.insert(id, drawn);
    let followed = controls.followed.remove(&id);
    if let Some(place) = followed.filter(|place| place.control.is_focused(window)) {
        follow(&place, window, cx);
    }
}

fn follow(
    place: &KeyboardPlace,
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let controls = cx.default_global::<DrawnControls>();
    let drawn = controls.drawn.get(&id);
    let Some(control) = drawn.and_then(|drawn| place.has_now(drawn)) else {
        return;
    };
    let place = place_of(control, window, cx);
    give_the_keyboard(place, window, cx);
}

pub(crate) fn place_of(
    control: FocusHandle,
    window: &Window,
    cx: &App,
) -> KeyboardPlace {
    let id = window.window_handle().window_id();
    let controls = cx.try_global::<DrawnControls>();
    let drawn = controls.and_then(|controls| controls.drawn.get(&id));
    KeyboardPlace::of(control, drawn.map_or(&[], Vec::as_slice))
}

pub(crate) fn give_the_keyboard(
    place: KeyboardPlace,
    window: &mut Window,
    cx: &mut App,
) {
    window.focus(&place.control);
    if !place.can_be_followed() {
        return;
    }
    let id = window.window_handle().window_id();
    let controls = cx.default_global::<DrawnControls>();
    controls.followed.insert(id, place);
}
