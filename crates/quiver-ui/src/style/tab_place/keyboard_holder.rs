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

pub fn is_the_holder(
    id: &ElementId,
    cx: &App,
) -> bool {
    let holder = cx.try_global::<KeyboardHolder>();
    holder.is_some_and(|holder| holder.0.as_ref() == Some(id))
}

pub(crate) fn has_one(
    cx: &mut App,
    draw: impl FnOnce(&mut App),
) -> bool {
    let before = std::mem::take(cx.default_global::<KeyboardHolder>());
    draw(cx);
    let has_one = cx.global::<KeyboardHolder>().0.is_some();
    if !has_one {
        cx.set_global(before);
    }
    has_one
}
