use std::collections::HashMap;

use gpui::{App, FocusHandle, Global, Window, WindowId};

use crate::keyboard::drawn_controls::{frame_drawn, place_of};
use crate::surfaces::modals::borrowed_keyboard::BorrowedKeyboard;
use crate::surfaces::modals::open_modal::OpenModal;

#[derive(Default)]
struct OpenModals {
    drawn: HashMap<WindowId, Vec<OpenModal>>,
    known: HashMap<WindowId, Vec<OpenModal>>,
    keyboard: HashMap<WindowId, BorrowedKeyboard>,
}

impl Global for OpenModals {}

impl OpenModals {
    fn has_one_in(
        &self,
        id: WindowId,
    ) -> bool {
        let mut lists = [&self.drawn, &self.known].into_iter();
        lists.any(|modals| modals.get(&id).is_some_and(|open| !open.is_empty()))
    }
}

pub fn has_open_modal(
    window: &Window,
    cx: &App,
) -> bool {
    let id = window.window_handle().window_id();
    cx.try_global::<OpenModals>()
        .is_some_and(|modals| modals.has_one_in(id))
}

pub(crate) fn drawn(
    popup: FocusHandle,
    first: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    if !has_open_modal(window, cx) {
        let keyboard = BorrowedKeyboard::from_the_page(window, cx);
        let modals = cx.default_global::<OpenModals>();
        modals.keyboard.insert(id, keyboard);
    }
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
    frame_drawn(window, cx);
    let id = window.window_handle().window_id();
    forget_closed_windows(cx);
    let modals = cx.default_global::<OpenModals>();
    let mut open = modals.drawn.remove(&id).unwrap_or_default();
    let known = modals.known.remove(&id).unwrap_or_default();
    for modal in &mut open {
        let before = known.iter().rfind(|before| before.popup == modal.popup);
        modal.left_at = before.and_then(|before| before.left_at.clone());
    }
    if let Some(top) = open.last_mut() {
        match top.has_the_keyboard(window, cx) {
            true => {
                top.left_at = window
                    .focused(cx)
                    .map(|focused| place_of(focused, window, cx))
            }
            false => top.take_the_keyboard(window, cx),
        }
    }
    let focused = window.focused(cx);
    let modals = cx.default_global::<OpenModals>();
    modals.known.insert(id, open);
    if let Some(keyboard) = modals.keyboard.get_mut(&id) {
        keyboard.record_where_it_is(focused);
    }
}

pub(crate) fn closed(
    popup: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let modals = cx.default_global::<OpenModals>();
    if let Some(known) = modals.known.get_mut(&id) {
        known.retain(|modal| modal.popup != *popup);
    }
    if modals.has_one_in(id) {
        return;
    }
    if let Some(keyboard) = modals.keyboard.remove(&id) {
        keyboard.give_back(window, cx);
    }
}

fn forget_closed_windows(cx: &mut App) {
    let windows = cx.windows();
    let is_there = |id: &WindowId| windows.iter().any(|window| window.window_id() == *id);
    let modals = cx.default_global::<OpenModals>();
    modals.known.retain(|id, _| is_there(id));
    modals.drawn.retain(|id, _| is_there(id));
    modals.keyboard.retain(|id, _| is_there(id));
}

#[cfg(test)]
mod tests;
