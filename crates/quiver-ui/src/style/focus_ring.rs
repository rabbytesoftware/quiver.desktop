use gpui::prelude::*;
use gpui::{div, px, Div, Hsla};

const WIDTH: f32 = 2.0;

#[derive(Debug, Clone, Copy)]
pub(crate) struct FocusRing {
    color: Hsla,
    radius: f32,
    outset: f32,
    width: f32,
}

impl FocusRing {
    pub(crate) fn around(
        color: Hsla,
        radius: f32,
        border: f32,
    ) -> Self {
        Self {
            color,
            radius: radius + WIDTH,
            outset: border + WIDTH,
            width: WIDTH,
        }
    }

    pub(crate) fn over_the_border(
        color: Hsla,
        radius: f32,
        border: f32,
    ) -> Self {
        Self {
            color,
            radius,
            outset: border,
            width: border,
        }
    }

    pub(crate) fn element(self) -> Div {
        let outside = px(-self.outset);
        div()
            .absolute()
            .top(outside)
            .left(outside)
            .right(outside)
            .bottom(outside)
            .rounded(px(self.radius))
            .border(px(self.width))
            .border_color(self.color)
    }
}
