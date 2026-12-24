use gpui::prelude::*;
use gpui::{
    canvas, div, relative, AnyElement, App, Axis, Div, ElementId, Entity, ScrollHandle,
    SharedString, Stateful, StyleRefinement, Window,
};

use crate::style::ids::child_id;
use crate::style::reveal::scrolled_to;
use crate::style::style_merge;
use crate::surfaces::scrolling::scroll_drag::ScrollDrag;
use crate::surfaces::scrolling::scroll_thumb::ScrollThumb;

#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    is_horizontal: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            is_horizontal: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn horizontal(
        mut self,
        is_horizontal: bool,
    ) -> Self {
        self.is_horizontal = is_horizontal;
        self
    }
}

impl Styled for ScrollArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ScrollArea {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollArea {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let handle = window
            .use_keyed_state(child_id(&self.id, "handle"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let drag =
            window.use_keyed_state(child_id(&self.id, "drag"), cx, |_, _| ScrollDrag::default());
        let group = SharedString::from(format!("scroll-{}", self.id));
        let thumb = |axis| ScrollThumb {
            area: self.id.clone(),
            group: group.clone(),
            axis,
            handle: handle.clone(),
            drag: drag.clone(),
        };
        let (down, across) = (thumb(Axis::Vertical), thumb(Axis::Horizontal));
        let content = div()
            .min_w_0()
            .when(!self.is_horizontal, |content| content.w_full())
            .when(self.is_horizontal, |content| content.min_w(relative(1.0)))
            .children(self.children);
        let viewport = viewport(child_id(&self.id, "viewport"), &handle)
            .when(self.is_horizontal, |viewport| viewport.overflow_x_scroll())
            .child(content);
        let selector = self.id.to_string();
        let mut area = div()
            .relative()
            .size_full()
            .min_h_0()
            .group(group)
            .debug_selector(move || selector)
            .child(viewport)
            .child(revealing(handle.clone()))
            .child(dragging(drag, handle))
            .child(down)
            .when(self.is_horizontal, |area| area.child(across));
        style_merge::apply(area.style(), &self.style);
        area
    }
}

fn viewport(
    id: ElementId,
    handle: &ScrollHandle,
) -> Stateful<Div> {
    div()
        .id(id)
        .size_full()
        .track_scroll(handle)
        .overflow_y_scroll()
        .on_scroll_wheel(|_, window, _| window.refresh())
}

fn revealing(handle: ScrollHandle) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let Some(wanted) = window.take_autoscroll() else {
                return;
            };
            let to = scrolled_to(wanted, handle.bounds(), handle.offset());
            if to != handle.offset() {
                handle.set_offset(to);
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
}

fn dragging(
    drag: Entity<ScrollDrag>,
    handle: ScrollHandle,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| ScrollDrag::listen(&drag, &handle, window),
    )
    .absolute()
    .size_full()
}
