use gpui::prelude::*;
use gpui::{actions, App, Div, FocusHandle, KeyBinding, Stateful, Window};

use crate::keyboard::steps::{focus_next, focus_previous};

actions!(quiver_modal, [NextControl, PreviousControl]);

const CONTEXT: &str = "QuiverModal";

type Step = fn(&mut Window, &mut App);

pub(crate) fn bind_tab_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", NextControl, Some(CONTEXT)),
        KeyBinding::new("shift-tab", PreviousControl, Some(CONTEXT)),
    ]);
}

fn step_inside(
    popup: &FocusHandle,
    step: Step,
    window: &mut Window,
    cx: &mut App,
) {
    let before = window.focused(cx);
    let mut first_outside = None;
    loop {
        step(window, cx);
        let reached = window.focused(cx);
        if popup.contains_focused(window, cx) {
            return;
        }
        if reached.is_none() || reached == first_outside {
            break;
        }
        first_outside = first_outside.or(reached);
    }
    if let Some(before) = before {
        window.focus(&before);
    }
}

pub(crate) fn keep_tab_inside(
    popup: Stateful<Div>,
    focus: &FocusHandle,
) -> Stateful<Div> {
    let (next, previous) = (focus.clone(), focus.clone());
    popup
        .key_context(CONTEXT)
        .on_action(move |_: &NextControl, window, cx| {
            step_inside(&next, focus_next, window, cx);
        })
        .on_action(move |_: &PreviousControl, window, cx| {
            step_inside(&previous, focus_previous, window, cx);
        })
}
