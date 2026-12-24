use gpui::prelude::*;
use gpui::{App, ClickEvent, Div, FocusHandle, Global, KeyDownEvent, Keystroke, Stateful};

use crate::style::pressable::ClickFn;

const PRESSING_KEYS: [&str; 2] = ["enter", "space"];

#[derive(Default)]
struct KeyWentDownOn(Option<FocusHandle>);

impl Global for KeyWentDownOn {}

pub(crate) fn forget_a_press_elsewhere(cx: &mut App) {
    cx.intercept_keystrokes(|_, window, cx| {
        let focused = window.focused(cx);
        let went_down_on = cx.default_global::<KeyWentDownOn>();
        if went_down_on.0 != focused {
            went_down_on.0 = None;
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
                cx.set_global(KeyWentDownOn(Some(pressed.clone())));
            }
        })
        .on_click(move |event, window, cx| {
            if is_whole(event, &released, cx) {
                act(event, window, cx);
            }
        })
}

fn is_whole(
    event: &ClickEvent,
    released: &FocusHandle,
    cx: &App,
) -> bool {
    match event {
        ClickEvent::Mouse(_) => true,
        ClickEvent::Keyboard(_) => {
            let went_down_on = cx.try_global::<KeyWentDownOn>();
            went_down_on.is_some_and(|control| control.0.as_ref() == Some(released))
        }
    }
}
