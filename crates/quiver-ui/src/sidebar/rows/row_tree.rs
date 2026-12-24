use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, ElementId, ScrollHandle, Window};

use crate::motion::glide::entered;
use crate::motion::pace::Pace;
use crate::style::ids::child_id;

const ENTRANCE: Pace = Pace::spring(320);
const COMES_FROM: f32 = -14.0;
const BOTTOM: f32 = 12.0;
const TAIL: f32 = 28.0;

#[derive(IntoElement)]
pub struct RowTree {
    id: ElementId,
    scroll: ScrollHandle,
    rows: Vec<AnyElement>,
}

impl RowTree {
    pub fn new(
        id: impl Into<ElementId>,
        scroll: &ScrollHandle,
        rows: Vec<AnyElement>,
    ) -> Self {
        Self {
            id: id.into(),
            scroll: scroll.clone(),
            rows,
        }
    }
}

impl RenderOnce for RowTree {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let shown = entered(child_id(&self.id, "entrance"), ENTRANCE, window, cx);
        let rows = div()
            .relative()
            .left(px(COMES_FROM * (1.0 - shown)))
            .opacity(shown.min(1.0))
            .flex()
            .flex_none()
            .flex_col()
            .pb(px(BOTTOM))
            .children(self.rows)
            .child(div().flex_none().h(px(TAIL)));
        let selector = self.id.to_string();
        div()
            .id(self.id)
            .debug_selector(move || selector)
            .size_full()
            .overflow_x_hidden()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(rows)
    }
}
