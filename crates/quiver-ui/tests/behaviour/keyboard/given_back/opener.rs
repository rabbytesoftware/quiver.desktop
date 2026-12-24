use gpui::prelude::*;
use gpui::{div, Context, Window};
use quiver_ui::{Button, Dialog};

#[derive(Default)]
pub struct Opener {
    pub is_asked: bool,
    pub presses: usize,
}

impl Render for Opener {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let press = cx.listener(|opener, _, _, cx| {
            opener.presses += 1;
            opener.is_asked = true;
            cx.notify();
        });
        let asks = Dialog::new("asks").open(self.is_asked);
        div()
            .size_full()
            .child(Button::new("opener").on_click(press))
            .child(asks)
    }
}
