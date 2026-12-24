use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, Window};
use quiver_ui::KeepsPlace as _;

pub(super) struct OneButton(pub Rc<Cell<bool>>);

impl Render for OneButton {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let button = self.0.get().then(|| div().id("button").tab_index(0));
        div().children(button).keeps_place("header", window, cx)
    }
}
