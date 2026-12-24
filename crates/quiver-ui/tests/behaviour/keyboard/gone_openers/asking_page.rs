use gpui::prelude::*;
use gpui::{div, App, ClickEvent, Context, Window};
use quiver_ui::{Button, Dialog, KeepsPlace};

#[derive(Default)]
pub struct AskingPage {
    pub gone: Vec<&'static str>,
    pub disabled: Option<&'static str>,
    pub open: Vec<&'static str>,
    pub pressed: Vec<&'static str>,
    pub dialogs_are_in_the_page: bool,
}

impl AskingPage {
    fn button(
        &self,
        id: &'static str,
        cx: &Context<Self>,
    ) -> Option<Button> {
        if self.gone.contains(&id) {
            return None;
        }
        let page = cx.entity();
        let press = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            page.update(cx, |page, _| page.pressed.push(id));
        };
        let is_disabled = self.disabled == Some(id);
        Some(Button::new(id).disabled(is_disabled).on_click(press))
    }

    fn dialog(
        &self,
        id: &'static str,
        buttons: [&'static str; 2],
        cx: &Context<Self>,
    ) -> Dialog {
        let page = cx.weak_entity();
        let buttons = buttons.map(|id| self.button(id, cx));
        Dialog::new(id)
            .open(self.open.contains(&id))
            .show_close(false)
            .on_dismiss(move |_, cx| {
                page.update(cx, |page, _| page.pressed.push(id)).unwrap();
            })
            .children(buttons.into_iter().flatten())
    }
}

impl Render for AskingPage {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let row = ["opener", "beside"].map(|id| self.button(id, cx));
        let row = div()
            .keeps_place("row", window, cx)
            .children(row.into_iter().flatten());
        let row = (!self.gone.contains(&"row")).then_some(row);
        let page = div()
            .keeps_place("page", window, cx)
            .children(self.button("first", cx))
            .children(row);
        let dialogs = [
            self.dialog("lower", ["lower first", "lower opener"], cx),
            self.dialog("upper", ["upper first", "upper last"], cx),
        ];
        let whole = div().size_full();
        match self.dialogs_are_in_the_page {
            true => whole.child(page.children(dialogs)),
            false => whole.child(page).children(dialogs),
        }
    }
}
