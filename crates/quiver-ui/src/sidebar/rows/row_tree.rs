use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Div, ElementId, ScrollHandle, Window};

use crate::motion::glide::{entered, followed};
use crate::motion::pace::Pace;
use crate::style::ids::child_id;
use crate::style::reveal::revealing;
use crate::style::tab_place::keeps_place::KeepsPlace;

const ENTRANCE: Pace = Pace::spring(320);
const SPRINGS_BACK: Pace = Pace::spring(300);
const COMES_FROM: f32 = -14.0;
const BOTTOM: f32 = 12.0;
const TAIL: f32 = 28.0;

#[derive(IntoElement)]
pub struct RowTree {
    id: ElementId,
    scroll: ScrollHandle,
    rows: Vec<AnyElement>,
    pull: Option<f32>,
    cover: Option<Div>,
    tail: Vec<AnyElement>,
    is_settled: bool,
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
            pull: None,
            cover: None,
            tail: Vec::new(),
            is_settled: false,
        }
    }

    pub fn pulled(
        mut self,
        down: Option<f32>,
    ) -> Self {
        self.pull = down;
        self
    }

    pub fn covered(
        mut self,
        cover: Option<Div>,
    ) -> Self {
        self.cover = cover;
        self
    }

    pub fn tail(
        mut self,
        element: impl IntoElement,
    ) -> Self {
        self.tail.push(element.into_any_element());
        self
    }

    pub fn settled(
        mut self,
        is_settled: bool,
    ) -> Self {
        self.is_settled = is_settled;
        self
    }

    fn entrance(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) -> f32 {
        if self.is_settled {
            return 1.0;
        }
        entered(child_id(&self.id, "entrance"), ENTRANCE, window, cx)
    }
}

fn over_the_rows(cover: Div) -> Div {
    cover
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .block_mouse_except_scroll()
}

impl RenderOnce for RowTree {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let shown = self.entrance(window, cx);
        let pull_id = child_id(&self.id, "pull");
        let dip = followed(pull_id, self.pull, 0.0, SPRINGS_BACK, window, cx);
        let tail = div().relative().flex_none().h(px(TAIL)).children(self.tail);
        let rows = div()
            .keeps_place(self.id.clone(), window, cx)
            .relative()
            .left(px(COMES_FROM * (1.0 - shown)))
            .top(px(dip))
            .opacity(shown.min(1.0))
            .flex()
            .flex_none()
            .flex_col()
            .pb(px(BOTTOM))
            .children(self.rows)
            .child(tail);
        let selector = self.id.to_string();
        let list = div()
            .id(self.id)
            .debug_selector(move || selector)
            .size_full()
            .overflow_x_hidden()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(rows);
        let [before, after] = revealing(self.scroll);
        div()
            .relative()
            .size_full()
            .child(before)
            .child(list)
            .child(after)
            .children(self.cover.map(over_the_rows))
    }
}
