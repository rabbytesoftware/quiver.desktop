use gpui::prelude::*;
use gpui::{div, Context, Entity, Focusable, Window};
use quiver_ui::{Dialog, Input, InputState, Sheet};

pub struct Page {
    pub fields: [Entity<InputState>; 2],
    pub has_sheet: bool,
    pub is_open: bool,
}

impl Render for Page {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let [below, inside] = &self.fields;
        let first = inside.focus_handle(cx);
        let inside = Input::new("inside", inside);
        let modal = match self.has_sheet {
            true => Sheet::new("over")
                .open(self.is_open)
                .child(inside)
                .into_any_element(),
            false => Dialog::new("over")
                .open(self.is_open)
                .first_focus(&first)
                .child(inside)
                .into_any_element(),
        };
        div()
            .size_full()
            .child(Input::new("below", below))
            .child(modal)
    }
}
