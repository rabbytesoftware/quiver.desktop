use gpui::prelude::*;
use gpui::{
    div, px, App, Axis, ElementId, Entity, MouseButton, ScrollHandle, SharedString, Window,
};

use crate::style::active_quiver::ActiveQuiver;
use crate::style::ids::child_id;
use crate::surfaces::scrolling::scroll_drag::ScrollDrag;
use crate::surfaces::scrolling::scroll_track::{ScrollTrack, MARGIN};

const WIDTH: f32 = 6.0;
const OPACITY: f32 = 0.2;

#[derive(IntoElement)]
pub(crate) struct ScrollThumb {
    pub area: ElementId,
    pub group: SharedString,
    pub axis: Axis,
    pub handle: ScrollHandle,
    pub drag: Entity<ScrollDrag>,
}

impl RenderOnce for ScrollThumb {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let Some((length, place)) = ScrollTrack::of(&self.handle, self.axis).thumb() else {
            return div().into_any_element();
        };
        let (length, start) = (px(length), px(MARGIN + place));
        let thumb = div()
            .absolute()
            .rounded_full()
            .bg(cx.quiver().palette.foreground.opacity(OPACITY))
            .opacity(0.0)
            .when(window.is_window_hovered(), |thumb| {
                thumb.group_hover(self.group, |style| style.opacity(1.0))
            });
        let (thumb, name) = match self.axis {
            Axis::Vertical => (
                thumb.right(px(MARGIN)).top(start).w(px(WIDTH)).h(length),
                "thumb-y",
            ),
            Axis::Horizontal => (
                thumb.bottom(px(MARGIN)).left(start).h(px(WIDTH)).w(length),
                "thumb-x",
            ),
        };
        let id = child_id(&self.area, name);
        let selector = id.to_string();
        thumb
            .id(id)
            .debug_selector(move || selector)
            .on_mouse_down(
                MouseButton::Left,
                ScrollDrag::start(&self.drag, &self.handle, self.axis),
            )
            .into_any_element()
    }
}
