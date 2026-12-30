use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    canvas, div, px, App, Bounds, Canvas, Div, ElementId, Pixels, Point, ScrollHandle, Window,
};

use crate::style::ids::child_id;

const ROOM: Pixels = px(40.0);

pub(crate) fn revealed(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let named = id.clone();
    let was_shown = window.use_keyed_state(child_id(id, "revealed"), cx, |_, _| false);
    let revealing = canvas(
        move |bounds, window, cx| {
            if !*was_shown.read(cx) {
                was_shown.update(cx, |shown, _| *shown = true);
                window.request_autoscroll(bounds);
            }
        },
        |_, (), _, _| {},
    );
    div()
        .debug_selector(move || format!("{named}-focused"))
        .size_full()
        .child(revealing.size_full())
}

pub(crate) fn revealing(handle: ScrollHandle) -> [Canvas<()>; 2] {
    let earlier: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
    let set_aside = Rc::clone(&earlier);
    let before = canvas(
        move |_, window, _| set_aside.set(window.take_autoscroll()),
        |_, (), _, _| {},
    );
    let after = canvas(
        move |_, window, cx| {
            if let Some(wanted) = window.take_autoscroll() {
                bring_into_view(wanted, &handle, window, cx);
            }
            if let Some(earlier) = earlier.take() {
                window.request_autoscroll(earlier);
            }
        },
        |_, (), _, _| {},
    );
    [before, after].map(Styled::absolute)
}

fn bring_into_view(
    wanted: Bounds<Pixels>,
    handle: &ScrollHandle,
    window: &Window,
    cx: &mut App,
) {
    let view = handle.bounds();
    let is_under_the_pointer = wanted.contains(&window.mouse_position());
    if is_under_the_pointer && is_whole(wanted, view) {
        return;
    }
    let to = scrolled_to(wanted, view, handle.offset());
    if to != handle.offset() {
        handle.set_offset(to);
        window.defer(cx, |window, _| window.refresh());
    }
}

fn is_whole(
    wanted: Bounds<Pixels>,
    view: Bounds<Pixels>,
) -> bool {
    view.top() <= wanted.top() && wanted.bottom() <= view.bottom()
}

fn scrolled_to(
    wanted: Bounds<Pixels>,
    view: Bounds<Pixels>,
    offset: Point<Pixels>,
) -> Point<Pixels> {
    let above = view.top() + ROOM - wanted.top();
    let below = wanted.bottom() + ROOM - view.bottom();
    let y = match (above > px(0.0), below > px(0.0)) {
        (true, _) => (offset.y + above).min(px(0.0)),
        (false, true) => offset.y - below,
        (false, false) => offset.y,
    };
    Point { y, ..offset }
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn what_takes_the_focus_is_brought_into_view_with_room_around_it() {
        let view = Bounds::new(point(px(0.0), px(100.0)), size(px(500.0), px(400.0)));
        let cases = [
            (200.0, -300.0, -300.0),
            (60.0, -300.0, -220.0),
            (60.0, -20.0, 0.0),
            (450.0, -300.0, -380.0),
        ];
        for (top, before, after) in cases {
            let wanted = Bounds::new(point(px(10.0), px(top)), size(px(90.0), px(90.0)));
            let offset = scrolled_to(wanted, view, point(px(0.0), px(before)));
            assert_eq!(offset.y, px(after), "at {top} from {before}");
        }
    }
}
