use gpui::prelude::*;
use gpui::{App, ClickEvent, Div, FocusHandle, KeyDownEvent, Keystroke, Stateful, Window};

use crate::keyboard::keyboards::{keyboard_of, keyboard_to_change};
use crate::style::pressable::ClickFn;

const PRESSING_KEYS: [&str; 2] = ["enter", "space"];

pub(crate) fn forget_a_press_elsewhere(cx: &mut App) {
    cx.intercept_keystrokes(|_, window, cx| {
        let focused = window.focused(cx);
        let keyboard = keyboard_to_change(window, cx);
        if keyboard.key_went_down_on != focused {
            keyboard.key_went_down_on = None;
        }
    })
    .detach();
}

pub(crate) fn is_a_press(event: &KeyDownEvent) -> bool {
    !event.is_held && is_a_pressing_key(&event.keystroke)
}

fn is_a_pressing_key(key: &Keystroke) -> bool {
    !key.modifiers.modified() && PRESSING_KEYS.contains(&key.key.as_str())
}

pub(crate) fn clicked(
    element: Stateful<Div>,
    focus: &FocusHandle,
    act: ClickFn,
) -> Stateful<Div> {
    let (pressed, released) = (focus.clone(), focus.clone());
    element
        .on_key_down(move |event, window, cx| {
            if is_a_press(event) && pressed.is_focused(window) {
                keyboard_to_change(window, cx).key_went_down_on = Some(pressed.clone());
            }
        })
        .on_click(move |event, window, cx| {
            if is_whole(event, &released, window, cx) {
                act(event, window, cx);
            }
        })
}

fn is_whole(
    event: &ClickEvent,
    released: &FocusHandle,
    window: &Window,
    cx: &App,
) -> bool {
    match event {
        ClickEvent::Mouse(_) => true,
        ClickEvent::Keyboard(_) => {
            let keyboard = keyboard_of(window, cx);
            keyboard.and_then(|keyboard| keyboard.key_went_down_on.as_ref()) == Some(released)
        }
    }
}
