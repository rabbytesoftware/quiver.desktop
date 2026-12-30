mod key_went_down_on;

use gpui::prelude::*;
use gpui::{App, ClickEvent, Div, FocusHandle, KeyDownEvent, Keystroke, Stateful};
use gpui_component::Root;

use self::key_went_down_on::KeyWentDownOn;
use crate::style::pressable::ClickFn;

const PRESSING_KEYS: [&str; 2] = ["enter", "space"];

pub(crate) fn forget_unfinished_presses(cx: &mut App) {
    cx.observe_new::<Root>(|_, window, cx| {
        let Some(window) = window else {
            return;
        };
        cx.observe_window_activation(window, |_, window, cx| {
            if !window.is_window_active() {
                forget_the_press(cx);
            }
        })
        .detach();
    })
    .detach();
    cx.intercept_keystrokes(|_, window, cx| {
        let focused = window.focused(cx);
        let went_down_on = cx.default_global::<KeyWentDownOn>();
        if went_down_on.0 != focused {
            went_down_on.0 = None;
        }
    })
    .detach();
}

fn forget_the_press(cx: &mut App) {
    cx.set_global(KeyWentDownOn::default());
}

pub(crate) fn forget_a_press_on(
    control: &FocusHandle,
    cx: &mut App,
) {
    let went_down_on = cx.try_global::<KeyWentDownOn>();
    if went_down_on.is_some_and(|went_down_on| went_down_on.0.as_ref() == Some(control)) {
        forget_the_press(cx);
    }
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
        .capture_key_up(|event, window, cx| {
            if PRESSING_KEYS.contains(&event.keystroke.key.as_str()) {
                window.defer(cx, |_, cx| forget_the_press(cx));
            }
        })
        .on_click(move |event, window, cx| {
            let went_down_on = std::mem::take(cx.default_global::<KeyWentDownOn>());
            if is_whole(event, &went_down_on, &released) {
                act(event, window, cx);
            }
        })
}

fn is_whole(
    event: &ClickEvent,
    went_down_on: &KeyWentDownOn,
    released: &FocusHandle,
) -> bool {
    match event {
        ClickEvent::Mouse(_) => true,
        ClickEvent::Keyboard(_) => went_down_on.0.as_ref() == Some(released),
    }
}
