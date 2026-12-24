use gpui::prelude::*;
use gpui::{canvas, div, px, App, Bounds, Div, ElementId, Pixels, Point, ScrollHandle, Window};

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

pub(crate) fn revealing(handle: ScrollHandle) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let Some(wanted) = window.take_autoscroll() else {
                return;
            };
            if !is_over(wanted, handle.bounds()) {
                return;
            }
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

fn is_over(
    wanted: Bounds<Pixels>,
    view: Bounds<Pixels>,
) -> bool {
    wanted.left() < view.right() && view.left() < wanted.right()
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
    fn what_stands_beside_the_view_moves_nothing_in_it() {
        let view = Bounds::new(point(px(300.0), px(0.0)), size(px(500.0), px(400.0)));
        for (left, is_there) in [(10.0, false), (310.0, true), (900.0, false)] {
            let wanted = Bounds::new(point(px(left), px(0.0)), size(px(90.0), px(30.0)));
            assert_eq!(is_over(wanted, view), is_there, "{left}");
        }
    }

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
