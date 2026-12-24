use gpui::prelude::*;
use gpui::{div, Context, Window};
use quiver_ui::{Button, Dialog};

pub struct Rows {
    pub shown: Vec<&'static str>,
    pub asked: Option<&'static str>,
    pub pressed: Vec<&'static str>,
}

impl Rows {
    fn row(
        &self,
        id: &'static str,
        cx: &Context<Self>,
    ) -> Button {
        Button::new(id).on_click(cx.listener(move |rows, _, _, cx| {
            rows.pressed.push(id);
            rows.asked = Some(id);
            cx.notify();
        }))
    }
}

impl Render for Rows {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let rows: Vec<Button> = self.shown.iter().map(|id| self.row(id, cx)).collect();
        let asks = Dialog::new("asks").open(self.asked.is_some());
        div().size_full().children(rows).child(asks)
    }
}
