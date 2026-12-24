use gpui::prelude::*;
use gpui::{
    canvas, point, px, size, App, Bounds, Canvas, ContentMask, Hsla, Pixels, Point,
    TransformationMatrix, Window,
};

const TILE: f32 = 64.0;

use crate::pictures::icon::paint_mask;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DotPattern {
    Art,
    Progress,
}

impl DotPattern {
    pub(crate) const ALL: [Self; 2] = [Self::Art, Self::Progress];

    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Art => "patterns/dots.svg",
            Self::Progress => "patterns/fine-dots.svg",
        }
    }

    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            Self::Art => include_bytes!("../../assets/patterns/dots.svg"),
            Self::Progress => include_bytes!("../../assets/patterns/fine-dots.svg"),
        }
    }

    pub(crate) fn in_color(
        self,
        color: Hsla,
    ) -> Canvas<()> {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let mask = Some(ContentMask { bounds });
                window.with_content_mask(mask, |window| self.paint(bounds, color, window, cx));
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn paint(
        self,
        bounds: Bounds<Pixels>,
        color: Hsla,
        window: &mut Window,
        cx: &App,
    ) {
        for origin in tiles(bounds) {
            let tile = Bounds::new(origin, size(px(TILE), px(TILE)));
            let unturned = TransformationMatrix::unit();
            paint_mask(self.path().into(), tile, unturned, color, window, cx);
        }
    }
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
