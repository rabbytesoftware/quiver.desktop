use gpui::{point, px, Bounds, Corners, Pixels};

use crate::painted_window::page_pieces::PagePieces;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PageCut {
    pub left: f32,
    pub right: f32,
    pub corners: Corners<Pixels>,
}

impl PageCut {
    pub(super) fn pieces(
        self,
        window: Bounds<Pixels>,
        scale: f32,
    ) -> PagePieces {
        let whole = |edge: Pixels| px((f32::from(edge) * scale).round() / scale);
        let (left_round, right_round) = (self.corners.top_left, self.corners.top_right);
        let (top, bottom) = (window.top(), window.bottom());
        let left = whole(window.left() + px(self.left));
        let right = whole(window.right() - px(self.right));
        let (past_left, past_right) = (whole(left + left_round), whole(right - right_round));
        let piece = |from: Pixels, to: Pixels, top: Pixels, bottom: Pixels| {
            Bounds::from_corners(point(from, top), point(to, bottom))
        };
        let below = |round: Pixels| whole(top + round);
        let above = |round: Pixels| whole(bottom - round);
        PagePieces {
            page: piece(left, right, top, bottom),
            beside: [
                piece(window.left(), left, top, bottom),
                piece(right, window.right(), top, bottom),
            ],
            inside: [
                piece(left, past_left, below(left_round), above(left_round)),
                piece(past_left, past_right, top, bottom),
                piece(past_right, right, below(right_round), above(right_round)),
            ],
            corners: [
                piece(left, past_left, top, below(left_round)),
                piece(left, past_left, above(left_round), bottom),
                piece(past_right, right, top, below(right_round)),
                piece(past_right, right, above(right_round), bottom),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{size, Point};

    use super::*;

    const RETINA: f32 = 2.0;

    fn window() -> Bounds<Pixels> {
        Bounds::new(Point::default(), size(px(1000.0), px(600.0)))
    }

    fn cut(
        [left, right]: [f32; 2],
        [left_round, right_round]: [f32; 2],
    ) -> PageCut {
        let corners = Corners {
            top_left: px(left_round),
            bottom_left: px(left_round),
            top_right: px(right_round),
            bottom_right: px(right_round),
        };
        PageCut {
            left,
            right,
            corners,
        }
    }

    fn piece(
        [left, top]: [f32; 2],
        [right, bottom]: [f32; 2],
    ) -> Bounds<Pixels> {
        Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom)))
    }

    #[test]
    fn a_page_beside_the_sidebar_is_cut_at_its_edge_and_its_round_corners() {
        let found = cut([260.0, 0.0], [14.0, 0.0]).pieces(window(), RETINA);
        let wanted = PagePieces {
            page: piece([260.0, 0.0], [1000.0, 600.0]),
            beside: [
                piece([0.0, 0.0], [260.0, 600.0]),
                piece([1000.0, 0.0], [1000.0, 600.0]),
            ],
            inside: [
                piece([260.0, 14.0], [274.0, 586.0]),
                piece([274.0, 0.0], [1000.0, 600.0]),
                piece([1000.0, 0.0], [1000.0, 600.0]),
            ],
            corners: [
                piece([260.0, 0.0], [274.0, 14.0]),
                piece([260.0, 586.0], [274.0, 600.0]),
                piece([1000.0, 0.0], [1000.0, 0.0]),
                piece([1000.0, 600.0], [1000.0, 600.0]),
            ],
        };
        assert_eq!(found, wanted);
        let [top_left, bottom_left, top_right, bottom_right] = wanted.corners;
        assert_eq!(found.at_the_top(), [top_left, top_right]);
        assert_eq!(found.at_the_foot(), [bottom_left, bottom_right]);
    }

    #[test]
    fn every_dot_of_the_window_belongs_to_exactly_one_piece() {
        for (edges, rounds, scale) in [
            ([260.0, 0.0], [14.0, 0.0], 1.0),
            ([0.0, 262.4], [0.0, 14.0], 1.25),
            ([331.3, -71.0], [14.0, 0.0], 1.5),
            ([0.0, 0.0], [14.0, 14.0], RETINA),
        ] {
            let pieces = cut(edges, rounds).pieces(window(), scale);
            let all = [&pieces.beside[..], &pieces.inside, &pieces.corners].concat();
            let dots = |side: f32| (0..(side * scale) as u16).map(f32::from);
            let rows = [0.0_f32, 13.0, 14.0, 17.0, 18.0, 300.0];
            for (across, down) in dots(1000.0).flat_map(|x| rows.map(|y| (x, y))) {
                let dot = [across, down].map(|dot| px((dot + 0.5) / scale));
                let holding = all.iter().filter(|piece| holds(piece, dot)).count();
                assert_eq!(holding, 1, "{edges:?} {across} {down}");
            }
        }
    }

    fn holds(
        piece: &Bounds<Pixels>,
        [x, y]: [Pixels; 2],
    ) -> bool {
        piece.left() < x && x < piece.right() && piece.top() < y && y < piece.bottom()
    }
}
