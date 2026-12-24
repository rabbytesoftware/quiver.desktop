use gpui::prelude::*;
use gpui::{div, App, ClickEvent, Context, Window};
use quiver_ui::{
    ask_first, open_menu, AlertRequest, AlertRole, Button, MenuLine, MenuPlace, Select,
    SelectOption,
};

use super::questions::Questions;

pub struct AskingButtons(pub Questions);

fn ask(
    _: &ClickEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let request = AlertRequest {
        title: "Remove Lab?".into(),
        message: "It is gone.".into(),
        cancel: "Cancel".into(),
        go: "Remove".into(),
        role: AlertRole::Destructive,
    };
    ask_first(request, |_, _| {}, window, cx);
}

fn choose(
    click: &ClickEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let lines = vec![MenuLine::item("One")];
    open_menu(MenuPlace::of(click), lines, |_, _, _| {}, window, cx);
}

impl Render for AskingButtons {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let heard = self.0.clone();
        let select = Select::new("select").options(vec![SelectOption::new("one", "One")]);
        div()
            .w(gpui::px(300.0))
            .child(Button::new("other").on_click(move |_, _, _| heard.0.borrow_mut().push("other")))
            .child(Button::new("ask").on_click(ask))
            .child(Button::new("choose").on_click(choose))
            .child(select)
    }
}
