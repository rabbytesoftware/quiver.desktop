use gpui::prelude::*;
use gpui::{div, px, App, Pixels, TextStyle, Window};

use crate::pictures::icon::Icon;
use crate::text::baseline::baseline_of;
use crate::text::hosted::forge_icon::ForgeIcon;

const LETTERS: &str = "H";
const TOP_OF_THE_DRAWING: f32 = 24.0 / 256.0;
const HEIGHT_OF_THE_DRAWING: f32 = 216.0 / 256.0;
const GAP: f32 = 0.3;

#[derive(IntoElement)]
pub(super) struct ForgeMark {
    pub icon: ForgeIcon,
    pub style: TextStyle,
    pub size: Pixels,
    pub line_height: Pixels,
}

impl ForgeMark {
    fn side(
        &self,
        window: &Window,
    ) -> Pixels {
        let text = window.text_system();
        let font = text.resolve_font(&self.style.font());
        text.cap_height(font, self.size) / HEIGHT_OF_THE_DRAWING
    }

    pub(super) fn width(
        &self,
        window: &Window,
    ) -> Pixels {
        self.side(window) + self.size * GAP
    }
}

impl RenderOnce for ForgeMark {
    fn render(
        self,
        window: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let (side, width) = (self.side(window), self.width(window));
        let runs = [self.style.to_run(LETTERS.len())];
        let line = window
            .text_system()
            .shape_line(LETTERS.into(), self.size, &runs, None);
        let letters = side * HEIGHT_OF_THE_DRAWING;
        let above = baseline_of(&line, self.line_height) - letters;
        let icon = Icon::new(self.icon.beside(self.style.font_weight))
            .size(side)
            .color(self.style.color);
        div()
            .debug_selector(|| "forge-mark".into())
            .relative()
            .flex_none()
            .w(width)
            .h(self.line_height)
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(above - side * TOP_OF_THE_DRAWING)
                    .child(icon),
            )
    }
}
