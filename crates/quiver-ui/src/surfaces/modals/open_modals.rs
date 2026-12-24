use std::collections::HashMap;

use gpui::{App, FocusHandle, Global, Window, WindowId};

use crate::surfaces::alerts::open_alerts::has_an_alert;
use crate::surfaces::modals::open_modal::OpenModal;

#[derive(Default)]
struct OpenModals {
    drawn: HashMap<WindowId, Vec<OpenModal>>,
    known: HashMap<WindowId, Vec<OpenModal>>,
}

impl Global for OpenModals {}

pub(crate) fn drawn(
    popup: FocusHandle,
    first: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let drawn = cx.default_global::<OpenModals>().drawn.entry(id);
    let drawn = drawn.or_default();
    drawn.push(OpenModal {
        popup,
        first,
        left_at: None,
    });
    if drawn.len() == 1 {
        window.defer(cx, give_the_top_one_the_keyboard);
    }
}

fn give_the_top_one_the_keyboard(
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    forget_closed_windows(cx);
    let modals = cx.default_global::<OpenModals>();
    let mut open = modals.drawn.remove(&id).unwrap_or_default();
    let known = modals.known.remove(&id).unwrap_or_default();
    for modal in &mut open {
        let before = known.iter().rfind(|before| before.popup == modal.popup);
        modal.left_at = before.and_then(|before| before.left_at.clone());
    }
    let top = open.last_mut().filter(|_| !has_an_alert(id, cx));
    if let Some(top) = top {
        match top.has_the_keyboard(window, cx) {
            true => top.left_at = window.focused(cx),
            false => top.take_the_keyboard(window),
        }
    }
    cx.default_global::<OpenModals>().known.insert(id, open);
}

fn forget_closed_windows(cx: &mut App) {
    let windows = cx.windows();
    let is_there = |id: &WindowId| windows.iter().any(|window| window.window_id() == *id);
    let modals = cx.default_global::<OpenModals>();
    modals.known.retain(|id, _| is_there(id));
    modals.drawn.retain(|id, _| is_there(id));
}

#[cfg(test)]
mod tests;
