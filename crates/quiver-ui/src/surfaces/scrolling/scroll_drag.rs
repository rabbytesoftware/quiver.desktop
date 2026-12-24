use gpui::{
    px, Along, App, Axis, Entity, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ScrollHandle,
    Window,
};

use crate::surfaces::scrolling::scroll_track::ScrollTrack;

#[derive(Default)]
pub(crate) struct ScrollDrag {
    axis: Option<Axis>,
    pointer: f32,
    scrolled: f32,
}

impl ScrollDrag {
    pub(crate) fn start(
        drag: &Entity<Self>,
        handle: &ScrollHandle,
        axis: Axis,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) {
        let (drag, handle) = (drag.clone(), handle.clone());
        move |event, _, cx| {
            let taken = Self {
                axis: Some(axis),
                pointer: f32::from(event.position.along(axis)),
                scrolled: ScrollTrack::of(&handle, axis).scrolled,
            };
            drag.update(cx, |drag, _| *drag = taken);
            cx.stop_propagation();
        }
    }

    pub(crate) fn listen(
        drag: &Entity<Self>,
        handle: &ScrollHandle,
        window: &mut Window,
    ) {
        let (moved, released, handle) = (drag.clone(), drag.clone(), handle.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
            moved.read(cx).follow(event, &handle, window);
        });
        window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
            released.update(cx, |drag, _| drag.axis = None);
        });
    }

    fn follow(
        &self,
        event: &MouseMoveEvent,
        handle: &ScrollHandle,
        window: &mut Window,
    ) {
        let Some(axis) = self.axis else {
            return;
        };
        let distance = f32::from(event.position.along(axis)) - self.pointer;
        let track = ScrollTrack::of(handle, axis);
        let Some(scrolled) = track.dragged(self.scrolled, distance) else {
            return;
        };
        handle.set_offset(handle.offset().apply_along(axis, |_| px(-scrolled)));
        window.refresh();
    }
}
