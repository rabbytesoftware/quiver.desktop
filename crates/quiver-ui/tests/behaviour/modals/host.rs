use gpui::prelude::*;
use gpui::{div, Context, Window};
use quiver_ui::{Dialog, DialogPanel, Sheet, SheetPanel};

pub(super) struct Host {
    has_sheet: bool,
    pub(super) is_open: bool,
}

impl Host {
    pub(super) fn with_dialog() -> Self {
        Self {
            has_sheet: false,
            is_open: true,
        }
    }

    pub(super) fn with_sheet() -> Self {
        Self {
            has_sheet: true,
            is_open: true,
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let close = cx.processor(|host: &mut Self, (), _, cx| {
            host.is_open = false;
            cx.notify();
        });
        if self.has_sheet {
            let sheet = Sheet::new("modal")
                .open(self.is_open)
                .on_dismiss(move |window, cx| close((), window, cx))
                .child(SheetPanel::new().child("Inside"));
            return div().size_full().child(sheet);
        }
        let dialog = Dialog::new("modal")
            .open(self.is_open)
            .on_dismiss(move |window, cx| close((), window, cx))
            .child(DialogPanel::new().child("Inside"));
        div().size_full().child(dialog)
    }
}
