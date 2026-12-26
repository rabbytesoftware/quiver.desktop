use gpui::prelude::*;
use gpui::{Div, Stateful};

use crate::presses::is_a_press;
use crate::surfaces::tooltips::tip::Tip;

pub trait TipExt: Sized {
    fn tip(
        self,
        tip: Tip,
    ) -> Self;
}

impl TipExt for Stateful<Div> {
    fn tip(
        self,
        tip: Tip,
    ) -> Self {
        let (pressed, pressed_by_key) = (tip.end(), tip.end());
        self.child(tip.probe())
            .capture_any_mouse_down(move |_, window, _| pressed(window))
            .capture_key_down(move |event, window, _| {
                if is_a_press(event) {
                    pressed_by_key(window);
                }
            })
            .tooltip(tip.builder())
    }
}
