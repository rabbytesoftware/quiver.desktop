use gpui::{fill, px, quad, BorderStyle, Bounds, ContentMask, Hsla, Pixels, Window};
use quiver_theme::gradient::Fill;

use crate::painted_window::wash::color_of;

pub(super) fn paint_corners(
    corners: [Bounds<Pixels>; 2],
    whole_page: Bounds<Pixels>,
    [outside, page]: [&Fill; 2],
    window_bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    for corner in corners {
        let radius = corner.size.width;
        if radius <= px(0.0) {
            continue;
        }
        let [outside, page] = [outside, page].map(|fill| color_in(corner, fill, window_bounds));
        window.with_content_mask(Some(ContentMask { bounds: corner }), |window| {
            window.paint_quad(fill(whole_page, page).corner_radii(radius));
            window.paint_quad(around(whole_page, radius, outside));
        });
    }
}

pub(super) fn paint_the_ground(
    corners: [Bounds<Pixels>; 2],
    outside: &Fill,
    window_bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    for corner in corners {
        window.paint_quad(fill(corner, color_in(corner, outside, window_bounds)));
    }
}

fn color_in(
    corner: Bounds<Pixels>,
    fill: &Fill,
    window_bounds: Bounds<Pixels>,
) -> Hsla {
    let area = [window_bounds.size.width, window_bounds.size.height].map(f64::from);
    let middle = corner.center() - window_bounds.origin;
    let at = [middle.x, middle.y].map(f64::from);
    color_of(fill.sample(at, area)).into()
}

fn around(
    page: Bounds<Pixels>,
    radius: Pixels,
    color: Hsla,
) -> gpui::PaintQuad {
    quad(
        page.dilate(radius),
        radius * 2.0,
        color.opacity(0.0),
        radius,
        color,
        BorderStyle::Solid,
    )
}
