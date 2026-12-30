use gpui::prelude::*;
use gpui::{div, Context, Window};
use quiver_ui::{tooltip, IconButton, IconName};

pub(super) struct Host;

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let button =
            |id: &'static str| IconButton::new(id, IconName::Gear).tooltip(tooltip("Hide sidebar"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_between()
            .child(button("top"))
            .child(button("bottom"))
    }
}
