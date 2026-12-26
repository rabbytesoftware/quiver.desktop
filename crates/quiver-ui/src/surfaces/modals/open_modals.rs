use std::collections::HashMap;

use gpui::{AnyWindowHandle, App, Context, FocusHandle, Global, Window, WindowId};

use crate::style::tab_place::came_from::CameFrom;
use crate::surfaces::alerts::kept_focus::{is_behind_an_alert, kept_focus};
use crate::surfaces::modals::modals_in_window::ModalsInWindow;
use crate::surfaces::modals::open_modal::OpenModal;

#[derive(Default)]
struct OpenModals {
    windows: HashMap<WindowId, ModalsInWindow>,
}

impl Global for OpenModals {}

pub fn has_open_modal(
    window: &Window,
    cx: &App,
) -> bool {
    let id = window.window_handle().window_id();
    let modals = cx.try_global::<OpenModals>();
    modals.is_some_and(|modals| modals.windows.contains_key(&id))
}

pub(crate) fn new_popup(
    window: &mut Window,
    cx: &mut Context<FocusHandle>,
) -> FocusHandle {
    let window = window.window_handle();
    cx.on_release(move |popup, cx| popup_gone(popup, window, cx))
        .detach();
    cx.focus_handle()
}

pub(crate) fn record(
    modal: OpenModal,
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let before = CameFrom::now(window, cx).or_else(|| kept_focus(id, cx));
    let windows = &mut cx.default_global::<OpenModals>().windows;
    let modals = windows
        .entry(id)
        .or_insert_with(|| ModalsInWindow::opened_from(before));
    modals.this_frame.push(modal);
    if modals.this_frame.len() == 1 {
        window.defer(cx, give_the_top_one_the_keyboard);
    }
}

fn give_the_top_one_the_keyboard(
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let Some(mut modals) = cx.default_global::<OpenModals>().windows.remove(&id) else {
        return;
    };
    modals.forget_a_field_of_the_first_one(window);
    let is_free = !is_behind_an_alert(window, cx);
    if let Some(top) = modals.end_the_frame().filter(|_| is_free) {
        top.take_the_keyboard(window, cx);
    }
    cx.default_global::<OpenModals>().windows.insert(id, modals);
}

fn popup_gone(
    popup: &FocusHandle,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let windows = &mut cx.default_global::<OpenModals>().windows;
    let id = window.window_id();
    let is_the_last = |modals: &ModalsInWindow| modals.have_all_gone_with(popup);
    if !windows.get(&id).is_some_and(is_the_last) {
        return;
    }
    if let Some(modals) = windows.remove(&id) {
        window
            .update(cx, |_, window, cx| {
                modals.give_the_keyboard_back(window, cx)
            })
            .ok();
    }
}

#[cfg(test)]
mod tests;
