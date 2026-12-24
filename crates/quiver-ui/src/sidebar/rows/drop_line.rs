use gpui::prelude::*;
use gpui::{div, px, App, Window};

use crate::sidebar::rows::tree_row::{TreeRow, ROW_MARGIN_X, ROW_MARGIN_Y};
use crate::style::active_quiver::ActiveQuiver;

const INSET: f32 = 8.0;
const LIFT: f32 = 1.0;
const ROW_BORDER: f32 = 1.0;
const INSET_IN_A_ROW: f32 = INSET - ROW_MARGIN_X - ROW_BORDER;
const ABOVE_A_ROW: f32 = -(LIFT + ROW_MARGIN_Y + ROW_BORDER);
const BELOW_A_ROW: f32 = ABOVE_A_ROW + TreeRow::PITCH;
const BETWEEN_ROWS: f32 = -LIFT;
const IN_THE_TAIL: f32 = 6.0;
const THICKNESS: f32 = 2.0;
const DOT: f32 = 4.0;

#[derive(IntoElement)]
pub struct DropLine {
    top: f32,
    inset: f32,
}

impl DropLine {
    pub fn above_a_row() -> Self {
        Self {
            top: ABOVE_A_ROW,
            inset: INSET_IN_A_ROW,
        }
    }

    pub fn below_a_row() -> Self {
        Self {
            top: BELOW_A_ROW,
            inset: INSET_IN_A_ROW,
        }
    }

    pub fn between_rows() -> Self {
        Self {
            top: BETWEEN_ROWS,
            inset: INSET,
        }
    }

    pub fn after_the_last_row() -> Self {
        Self {
            top: IN_THE_TAIL,
            inset: INSET,
        }
    }
}

impl RenderOnce for DropLine {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let color = cx.quiver().palette.drop_line;
        let dot = div()
            .absolute()
            .left(px(-INSET))
            .top(px(-LIFT))
            .size(px(DOT))
            .rounded_full()
            .bg(color);
        div()
            .debug_selector(|| "drop-line".into())
            .absolute()
            .left(px(self.inset))
            .right(px(self.inset))
            .top(px(self.top))
            .h(px(THICKNESS))
            .rounded_full()
            .bg(color)
            .child(dot)
    }
}
