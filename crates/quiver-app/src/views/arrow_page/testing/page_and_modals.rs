use gpui::prelude::*;
use gpui::{div, Context, Entity, IntoElement, Window};

use crate::model::AppModel;
use crate::views::arrow_page::ArrowPageView;

pub struct PageAndModals {
    pub app: Entity<AppModel>,
    pub page: Entity<ArrowPageView>,
}

impl Render for PageAndModals {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let modals = &self.app.read(cx).modals;
        div()
            .size_full()
            .child(self.page.clone())
            .children(modals.views().cloned())
    }
}
