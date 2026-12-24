use gpui::prelude::*;
use gpui::{div, AnyElement, Context, Window};
use quiver_ui::{Button, Dialog};

pub const LIST_CLOSED: &str = "list closed";

pub struct Rows {
    pub shown: Vec<&'static str>,
    pub disabled: Option<&'static str>,
    pub asked: Option<&'static str>,
    pub pressed: Vec<&'static str>,
    pub are_in_a_dialog: bool,
}

impl Rows {
    fn row(
        &self,
        id: &'static str,
        cx: &Context<Self>,
    ) -> Button {
        Button::new(id)
            .disabled(self.disabled == Some(id))
            .on_click(cx.listener(move |rows, _, _, cx| {
                rows.pressed.push(id);
                rows.asked = Some(id);
                cx.notify();
            }))
    }

    fn list(
        &self,
        cx: &Context<Self>,
    ) -> AnyElement {
        let rows: Vec<Button> = self.shown.iter().map(|id| self.row(id, cx)).collect();
        if !self.are_in_a_dialog {
            return div().children(rows).into_any_element();
        }
        let list = cx.weak_entity();
        Dialog::new("list")
            .open(true)
            .show_close(false)
            .on_dismiss(move |_, cx| {
                list.update(cx, |rows, _| rows.pressed.push(LIST_CLOSED))
                    .unwrap();
            })
            .children(rows)
            .into_any_element()
    }
}

impl Render for Rows {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let asks = Dialog::new("asks").open(self.asked.is_some());
        div().size_full().child(self.list(cx)).child(asks)
    }
}
