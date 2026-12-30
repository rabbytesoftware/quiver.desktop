use gpui::prelude::*;
use gpui::{canvas, point, px, Bounds, Hsla, Path, PathBuilder, Pixels, Point, Result};
use quiver_theme::Radius;

const LINE: Pixels = px(1.0);
const DASH: Pixels = px(3.0);
const GAP: Pixels = px(3.0);
const OVER_THE_BORDER: Pixels = px(-1.0);

pub(crate) fn dashed_outline(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| match dashes_around(bounds) {
            Ok(dashes) => window.paint_path(dashes, color),
            Err(error) => log::warn!("the outline of a row could not be drawn: {error}"),
        },
    )
    .absolute()
    .top(OVER_THE_BORDER)
    .left(OVER_THE_BORDER)
    .right(OVER_THE_BORDER)
    .bottom(OVER_THE_BORDER)
}

fn dashes_around(bounds: Bounds<Pixels>) -> Result<Path<Pixels>> {
    let middle = bounds.inset(LINE / 2.0);
    let radius = px(Radius::ROW) - LINE / 2.0;
    let round = point(radius, radius);
    let (left, right) = (middle.left(), middle.right());
    let (top, bottom) = (middle.top(), middle.bottom());
    let mut path = PathBuilder::stroke(LINE).dash_array(&[DASH, GAP]);
    path.move_to(point(left + radius, top));
    let sides: [[Point<Pixels>; 2]; 4] = [
        [point(right - radius, top), point(right, top + radius)],
        [point(right, bottom - radius), point(right - radius, bottom)],
        [point(left + radius, bottom), point(left, bottom - radius)],
        [point(left, top + radius), point(left + radius, top)],
    ];
    for [straight, turned] in sides {
        path.line_to(straight);
        path.arc_to(round, px(0.0), false, true, turned);
    }
    path.build()
}
