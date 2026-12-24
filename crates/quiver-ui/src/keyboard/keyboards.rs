use std::collections::HashMap;

use gpui::{App, FocusHandle, Global, Window, WindowId};

use crate::keyboard::keyboard_place::KeyboardPlace;
use crate::keyboard::window_keyboard::WindowKeyboard;

#[derive(Default)]
struct Keyboards(HashMap<WindowId, WindowKeyboard>);

impl Global for Keyboards {}

pub(crate) fn keyboard_of<'a>(
    window: &Window,
    cx: &'a App,
) -> Option<&'a WindowKeyboard> {
    let id = window.window_handle().window_id();
    cx.try_global::<Keyboards>()?.0.get(&id)
}

pub(crate) fn keyboard_to_change<'a>(
    window: &Window,
    cx: &'a mut App,
) -> &'a mut WindowKeyboard {
    let id = window.window_handle().window_id();
    cx.default_global::<Keyboards>().0.entry(id).or_default()
}

pub(crate) fn control_drawn(
    control: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let has_the_keyboard = control.is_focused(window);
    let keyboard = keyboard_to_change(window, cx);
    if has_the_keyboard {
        let before = keyboard.drawn_so_far.clone();
        keyboard.place = Some(KeyboardPlace::behind(before, control.clone()));
    }
    keyboard.drawn_so_far.push(control.clone());
    if keyboard.drawn_so_far.len() == 1 {
        window.defer(cx, frame_drawn);
    }
}

fn frame_drawn(
    window: &mut Window,
    cx: &mut App,
) {
    keyboard_to_change(window, cx).drawn_so_far.clear();
    let open: Vec<WindowId> = cx.windows().iter().map(|other| other.window_id()).collect();
    let keyboards = cx.default_global::<Keyboards>();
    keyboards.0.retain(|id, _| open.contains(id));
}
