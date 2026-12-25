use gpui::prelude::*;
use gpui::{div, px, App, Div, Entity, Focusable, Window};
use quiver_ui::inspect::Kind;
use quiver_ui::InputState;

use crate::views::caption::field_caption;
use crate::views::settings::rows::reported;

const GAP: f32 = 4.0;
const FOCUSED: &str = "[focused]";

pub(super) fn labelled(
    id: &'static str,
    label: String,
    control: impl IntoElement,
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
) -> Div {
    let said = match state.focus_handle(cx).is_focused(window) {
        true => FOCUSED,
        false => "",
    };
    div()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .child(field_caption(&label, cx))
        .child(reported(control, id, Kind::Input, label, said))
}
