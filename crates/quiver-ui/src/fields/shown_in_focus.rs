use gpui::prelude::*;
use gpui::{div, px, App, Div, ElementId, Entity, Focusable, Window};
use gpui_component::input::InputState;

use crate::style::reveal::revealed;

pub(crate) fn shown_in_focus(
    id: &ElementId,
    state: &Entity<InputState>,
    border: f32,
    window: &mut Window,
    cx: &mut App,
) -> Option<Div> {
    if !state.focus_handle(cx).is_focused(window) {
        return None;
    }
    let shown = revealed(id, window, cx);
    Some(div().absolute().inset(px(-border)).child(shown))
}
