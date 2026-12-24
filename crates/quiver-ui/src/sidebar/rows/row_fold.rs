use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, ElementId, Window};

use crate::motion::glide::glided;
use crate::sidebar::rows::row_button::TURN;
use crate::sidebar::rows::tree_row::TreeRow;

const INDENT: f32 = 14.0;

#[derive(IntoElement)]
pub struct RowFold {
    id: ElementId,
    is_open: bool,
    count: usize,
    rows: Vec<AnyElement>,
}

impl RowFold {
    pub fn new(
        id: impl Into<ElementId>,
        is_open: bool,
        count: usize,
        rows: Vec<AnyElement>,
    ) -> Self {
        Self {
            id: id.into(),
            is_open,
            count,
            rows,
        }
    }
}

impl RenderOnce for RowFold {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let height = self.count as f32 * TreeRow::PITCH;
        let shown = glided(self.id, f32::from(u8::from(self.is_open)), TURN, window, cx);
        if shown <= 0.0 {
            return div();
        }
        div()
            .debug_selector(|| "row-fold".into())
            .flex()
            .flex_none()
            .flex_col()
            .when(shown < 1.0, |fold| {
                fold.overflow_hidden().h(px(height * shown))
            })
            .opacity(shown)
            .pl(px(INDENT))
            .children(self.rows)
    }
}
