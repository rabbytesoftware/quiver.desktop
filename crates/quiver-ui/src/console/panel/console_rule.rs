use gpui::prelude::*;
use gpui::{canvas, px, App, Window};

use crate::console::panel::console_card::ConsoleCard;
use crate::console::panel::console_shape::ConsoleShape;
use crate::style::active_quiver::ActiveQuiver;

#[derive(IntoElement)]
pub struct ConsoleRule(ConsoleCard);

impl ConsoleRule {
    pub const THICKNESS: f32 = 1.0;

    pub fn on(card: ConsoleCard) -> Self {
        Self(card)
    }
}

impl RenderOnce for ConsoleRule {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let line = cx.quiver().palette.line;
        canvas(
            |_, _, _| (),
            move |rule, (), window, _| {
                let shape = ConsoleShape::of(rule, px(0.0), &self.0);
                shape.paint(rule, line, window);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(Self::THICKNESS))
    }
}
