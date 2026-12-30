use gpui::prelude::*;
use gpui::{div, Context, Window};
use quiver_ui::{tooltip, IconButton, IconName};

#[derive(Default)]
pub(super) struct Opener {
    pub(super) has_opened: bool,
}

impl Render for Opener {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let tip = tooltip("More").not_while_open(self.has_opened);
        let button = IconButton::new("more", IconName::Gear).tooltip(tip);
        div().size_full().child(button)
    }
}
