use gpui::prelude::*;
use gpui::{div, px, Context, SharedString, Window};
use quiver_ui::{Select, SelectOption};

pub(super) struct Host {
    pub(super) value: SharedString,
    pub(super) is_disabled: bool,
}

impl Host {
    pub(super) fn enabled() -> Self {
        Self {
            value: "a".into(),
            is_disabled: false,
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().w(px(200.)).child(
            Select::new("sel")
                .options(vec![
                    SelectOption::new("a", "Alpha"),
                    SelectOption::new("b", "Beta"),
                ])
                .value(Some(self.value.clone()))
                .disabled(self.is_disabled)
                .on_change(cx.processor(|this, value, _, cx| {
                    this.value = value;
                    cx.notify();
                })),
        )
    }
}
