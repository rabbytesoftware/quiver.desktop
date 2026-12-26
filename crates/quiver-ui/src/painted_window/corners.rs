use gpui::{fill, px, quad, BorderStyle, Bounds, ContentMask, Hsla, Pixels, Window};
use quiver_theme::gradient::Fill;

use crate::painted_window::page_pieces::PagePieces;
use crate::painted_window::wash::color_of;

pub(super) fn paint_corners(
    pieces: &PagePieces,
    [outside, page]: [&Fill; 2],
    window_bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let area = [window_bounds.size.width, window_bounds.size.height].map(f64::from);
    for corner in pieces.corners {
        let radius = corner.size.width;
        if radius <= px(0.0) {
            continue;
        }
        let middle = corner.center() - window_bounds.origin;
        let at = [middle.x, middle.y].map(f64::from);
        let [outside, page] = [outside, page].map(|fill| color_of(fill.sample(at, area)).into());
        window.with_content_mask(Some(ContentMask { bounds: corner }), |window| {
            window.paint_quad(fill(pieces.page, page).corner_radii(radius));
            window.paint_quad(around(pieces.page, radius, outside));
        });
    }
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
