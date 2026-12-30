use gpui::prelude::*;
use gpui::{div, Context, Entity, Window};

use crate::model::AppModel;

pub struct ModalsOf(pub Entity<AppModel>);

impl Render for ModalsOf {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let modals = &self.0.read(cx).modals;
        div().size_full().children(modals.views().cloned())
    }
}
