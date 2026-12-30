use gpui::prelude::*;
use gpui::{div, App, ClickEvent, Context, Window};
use quiver_ui::{ask_first, AlertRequest, AlertRole, Button, KeepsPlace};

pub struct Rows {
    pub shown: Vec<&'static str>,
    pub pressed: Vec<&'static str>,
}

impl Rows {
    fn remove(
        id: &'static str,
        cx: &Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let rows = cx.entity();
        move |_, window, cx| {
            let gone = rows.clone();
            rows.update(cx, |rows, _| rows.pressed.push(id));
            let go = move |_: &mut Window, cx: &mut App| {
                gone.update(cx, |rows, cx| {
                    rows.shown.retain(|shown| *shown != id);
                    cx.notify();
                });
            };
            ask_first(question(), go, window, cx);
        }
    }
}

fn question() -> AlertRequest {
    AlertRequest {
        title: "Remove Lab?".into(),
        message: "It is gone.".into(),
        cancel: "Cancel".into(),
        go: "Remove".into(),
        role: AlertRole::Destructive,
    }
}

impl Render for Rows {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let shown = self.shown.iter().copied();
        let rows = shown.map(|id| Button::new(id).on_click(Self::remove(id, cx)));
        let rows: Vec<_> = rows.collect();
        div()
            .size_full()
            .child(Button::new("first").on_click(Self::remove("first", cx)))
            .child(div().keeps_place("rows", window, cx).children(rows))
    }
}
