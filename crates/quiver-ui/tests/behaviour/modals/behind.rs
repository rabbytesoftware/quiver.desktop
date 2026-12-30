use gpui::prelude::*;
use gpui::{div, Context, Window};
use quiver_ui::{Button, Dialog, DialogPanel};

use super::INSIDE;

#[derive(Default)]
pub(super) struct Behind {
    pub(super) pressed: Vec<&'static str>,
}

impl Behind {
    fn button(
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> Button {
        let press = cx.listener(move |view: &mut Self, _, _, _| view.pressed.push(id));
        Button::new(id).label(id).on_click(press)
    }
}

impl Render for Behind {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let inside = INSIDE.map(|id| Self::button(id, cx));
        let dialog = Dialog::new("modal")
            .open(true)
            .show_close(false)
            .child(DialogPanel::new().children(inside));
        div()
            .size_full()
            .child(Self::button("before", cx))
            .child(dialog)
            .child(Self::button("after", cx))
    }
}
