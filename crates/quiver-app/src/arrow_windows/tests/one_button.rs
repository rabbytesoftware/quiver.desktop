use gpui::prelude::*;
use gpui::{div, Window};

pub(super) struct OneButton;

impl Render for OneButton {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        div().id("button").tab_index(0)
    }
}
