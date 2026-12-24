use gpui::prelude::*;
use gpui::{
    canvas, point, px, size, Bounds, Canvas, Hsla, Pixels, Point, TransformationMatrix, Window,
};

use crate::pictures::icon::paint_mask;

pub(crate) const PATH: &str = "patterns/dots.svg";
pub(crate) const BYTES: &[u8] = include_bytes!("../../assets/patterns/dots.svg");
const TILE: f32 = 64.0;

pub fn dot_pattern(color: Hsla) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            window.with_content_mask(Some(gpui::ContentMask { bounds }), |window: &mut Window| {
                for origin in tiles(bounds) {
                    let tile = Bounds::new(origin, size(px(TILE), px(TILE)));
                    let unturned = TransformationMatrix::unit();
                    paint_mask(PATH.into(), tile, unturned, color, window, cx);
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn tiles(bounds: Bounds<Pixels>) -> impl Iterator<Item = Point<Pixels>> {
    let columns = (bounds.size.width / px(TILE)).ceil() as usize;
    let rows = (bounds.size.height / px(TILE)).ceil() as usize;
    let places = (0..rows).flat_map(move |row| (0..columns).map(move |column| (row, column)));
    places.map(move |(row, column)| {
        let offset = point(px(TILE * column as f32), px(TILE * row as f32));
        bounds.origin + offset
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pattern_covers_the_whole_area_from_its_corner() {
        let area = Bounds::new(point(px(10.0), px(5.0)), size(px(130.0), px(64.0)));
        let placed: Vec<_> = tiles(area).collect();
        let expected = [10.0, 74.0, 138.0].map(|x| point(px(x), px(5.0)));
        assert_eq!(placed, expected);
    }
}
