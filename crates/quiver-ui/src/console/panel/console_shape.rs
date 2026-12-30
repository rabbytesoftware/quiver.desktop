use gpui::{point, Bounds, Corners, Hsla, Pixels, Window};

use crate::console::panel::console_card::ConsoleCard;
use crate::console::panel::shape_piece::ShapePiece;

const NONE: Pixels = Pixels::ZERO;

#[derive(Debug, Clone, PartialEq)]
pub(in crate::console) struct ConsoleShape {
    left: Pixels,
    right: Pixels,
    top: Pixels,
    foot: Pixels,
    radius: Pixels,
    corners: Corners<Pixels>,
    deepest: Pixels,
}

impl ConsoleShape {
    pub(in crate::console) fn of(
        view: Bounds<Pixels>,
        radius: Pixels,
        card: &ConsoleCard,
    ) -> Self {
        Self {
            left: view.left(),
            right: view.right(),
            top: view.top(),
            foot: card.foot(),
            radius,
            corners: card.corners,
            deepest: card.deepest_corner(),
        }
    }

    pub(in crate::console) fn paint(
        &self,
        part: Bounds<Pixels>,
        colour: Hsla,
        window: &mut Window,
    ) {
        for piece in self.pieces(part).into_iter().flatten() {
            piece.paint(colour, (NONE, colour), window);
        }
    }

    pub(super) fn paint_whole(
        &self,
        colour: Hsla,
        (line, line_colour): (Pixels, Hsla),
        window: &mut Window,
    ) {
        let [above, in_the_corners] = self.pieces(self.between(self.top, self.foot));
        if let Some(piece) = in_the_corners {
            piece.paint(colour, (NONE, line_colour), window);
        }
        match above {
            Some(piece) => piece.paint(colour, (line, line_colour), window),
            None => self.paint(self.between(self.top, self.top + line), line_colour, window),
        }
    }

    pub(super) fn pieces(
        &self,
        part: Bounds<Pixels>,
    ) -> [Option<ShapePiece>; 2] {
        let corners_begin = self.corners_begin();
        let room = (corners_begin - self.top).max(NONE);
        let radius = self.radius.min(room);
        let above = ShapePiece {
            within: part.intersect(&self.between(self.top, corners_begin)),
            shape: self.between(self.top, self.foot.max(self.top + self.radius * 2.0)),
            corners: Corners {
                top_left: radius,
                top_right: radius,
                ..Corners::default()
            },
        };
        let tall = corners_begin.min(self.top) - self.deepest * 2.0;
        let in_the_corners = ShapePiece {
            within: part.intersect(&self.between(corners_begin.max(self.top), self.foot)),
            shape: self.between(tall, self.foot),
            corners: Corners {
                top_left: NONE,
                top_right: NONE,
                ..self.corners
            },
        };
        [above, in_the_corners].map(|piece| Some(piece).filter(|piece| !piece.within.is_empty()))
    }

    fn corners_begin(&self) -> Pixels {
        self.foot - self.deepest
    }

    fn between(
        &self,
        top: Pixels,
        foot: Pixels,
    ) -> Bounds<Pixels> {
        Bounds::from_corners(point(self.left, top), point(self.right, foot.max(top)))
    }
}

#[cfg(test)]
mod tests;
