use gpui::prelude::*;
use gpui::{Div, KeyDownEvent, Stateful};

const ENTER: &str = "enter";

pub(crate) fn one_line(field: Stateful<Div>) -> Stateful<Div> {
    field.on_key_down(|event: &KeyDownEvent, _, cx| {
        if event.keystroke.key == ENTER {
            cx.stop_propagation();
        }
    })
}
