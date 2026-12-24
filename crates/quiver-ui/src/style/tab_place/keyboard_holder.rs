use gpui::{App, ElementId, FocusHandle, Global, Window};

#[derive(Default)]
struct KeyboardHolder(Option<ElementId>);

impl Global for KeyboardHolder {}

pub(crate) fn note_the_holder(
    id: &ElementId,
    focus: &FocusHandle,
    window: &Window,
    cx: &mut App,
) {
    let has_the_keyboard = focus.contains_focused(window, cx);
    if has_the_keyboard {
        return cx.set_global(KeyboardHolder(Some(id.clone())));
    }
    if is_the_holder(id, cx) {
        cx.set_global(KeyboardHolder(None));
    }
}

pub(crate) fn the_holder(cx: &App) -> Option<&ElementId> {
    cx.try_global::<KeyboardHolder>()?.0.as_ref()
}

pub fn is_the_holder(
    id: &ElementId,
    cx: &App,
) -> bool {
    the_holder(cx) == Some(id)
}
