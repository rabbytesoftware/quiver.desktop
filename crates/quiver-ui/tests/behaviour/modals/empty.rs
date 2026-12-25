use gpui::prelude::*;
use gpui::{div, Context, Window};
use quiver_ui::{Button, Dialog};

pub(super) struct Empty;

impl Render for Empty {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let dialog = Dialog::new("modal").open(true).show_close(false);
        div()
            .size_full()
            .child(Button::new("before").label("before"))
            .child(dialog)
    }
}
