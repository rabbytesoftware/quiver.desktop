use gpui::prelude::*;
use gpui::{
    canvas, App, Bounds, Entity, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Window,
};

use crate::choices::slider::ChangeFn;
use crate::choices::slider_scale::SliderScale;

#[derive(Default)]
pub(crate) struct SliderDrag {
    pub track: Bounds<Pixels>,
    is_dragging: bool,
}

impl SliderDrag {
    pub(crate) fn follow(
        drag: &Entity<Self>,
        scale: SliderScale,
        report: ChangeFn,
    ) -> impl IntoElement {
        let (measured, drag) = (drag.clone(), drag.clone());
        canvas(
            move |bounds, _, cx| measured.update(cx, |drag, _| drag.track = bounds),
            move |_, _, window, _| listen(&drag, scale, report, window),
        )
        .absolute()
        .size_full()
    }

    pub(crate) fn start(
        drag: Entity<Self>,
        scale: SliderScale,
        report: ChangeFn,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) {
        move |event, window, cx| {
            let track = drag.update(cx, |drag, _| {
                drag.is_dragging = true;
                drag.track
            });
            report(scale.value_at(event.position.x, track), window, cx);
        }
    }
}

fn listen(
    drag: &Entity<SliderDrag>,
    scale: SliderScale,
    report: ChangeFn,
    window: &mut Window,
) {
    let (moved, released) = (drag.clone(), drag.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
        let drag = moved.read(cx);
        if !drag.is_dragging {
            return;
        }
        report(scale.value_at(event.position.x, drag.track), window, cx);
    });
    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
        released.update(cx, |drag, _| drag.is_dragging = false);
    });
}
