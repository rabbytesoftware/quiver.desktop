use gpui::prelude::*;
use gpui::{div, px, Context, Entity, FocusHandle, Render, ScrollHandle, Window};

use crate::views::console::ConsoleDock;

const TALL: f32 = 6000.0;

pub(super) struct Page {
    pub(super) dock: Entity<ConsoleDock>,
    pub(super) scroll: ScrollHandle,
    pub(super) focus: FocusHandle,
}

impl Render for Page {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let page = div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .track_focus(&self.focus)
            .child(div().h(px(TALL)));
        div().size_full().child(page).child(self.dock.clone())
    }
}
