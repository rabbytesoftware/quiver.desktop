use gpui::{px, size, Bounds};

use super::*;

const CARD: [f32; 4] = [260.0, 0.0, 1000.0, 600.0];

fn bounds([left, top, right, bottom]: [f32; 4]) -> Bounds<Pixels> {
    Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom)))
}

fn shape(top: f32) -> ConsoleShape {
    let card = ConsoleCard::standing_at(bounds(CARD)).rounded(Corners {
        bottom_left: px(14.0),
        ..Corners::default()
    });
    let view = Bounds::new(point(px(260.0), px(top)), size(px(740.0), px(340.0)));
    ConsoleShape::of(view, px(12.0), &card)
}

fn above(
    within: [f32; 4],
    [top, foot]: [f32; 2],
    radius: f32,
) -> Option<ShapePiece> {
    Some(ShapePiece {
        within: bounds(within),
        shape: bounds([260.0, top, 1000.0, foot]),
        corners: Corners {
            top_left: px(radius),
            top_right: px(radius),
            ..Corners::default()
        },
    })
}

fn in_the_corners(
    within: [f32; 4],
    top: f32,
) -> Option<ShapePiece> {
    Some(ShapePiece {
        within: bounds(within),
        shape: bounds([260.0, top, 1000.0, 600.0]),
        corners: Corners {
            bottom_left: px(14.0),
            ..Corners::default()
        },
    })
}

#[test]
fn whatever_reaches_into_the_corners_of_the_card_is_cut_as_the_card_is_in_every_stage() {
    for (top, wanted) in [
        (
            260.0,
            [
                above([260.0, 260.0, 1000.0, 586.0], [260.0, 600.0], 12.0),
                in_the_corners([260.0, 586.0, 1000.0, 600.0], 232.0),
            ],
        ),
        (
            578.0,
            [
                above([260.0, 578.0, 1000.0, 586.0], [578.0, 602.0], 8.0),
                in_the_corners([260.0, 586.0, 1000.0, 600.0], 550.0),
            ],
        ),
        (
            590.0,
            [None, in_the_corners([260.0, 590.0, 1000.0, 600.0], 558.0)],
        ),
        (600.0, [None, None]),
    ] {
        let found = shape(top).pieces(bounds([260.0, top, 1000.0, top + 340.0]));
        assert_eq!(found, wanted, "{top}");
    }
}

#[test]
fn a_row_is_cut_only_where_it_reaches_into_a_corner() {
    let shape = shape(260.0);
    let row = |top: f32| [260.0, top, 1000.0, top + 22.0];
    let whole = |within| above(within, [260.0, 600.0], 12.0);
    for (top, wanted) in [
        (300.0, [whole(row(300.0)), None]),
        (
            570.0,
            [
                whole([260.0, 570.0, 1000.0, 586.0]),
                in_the_corners([260.0, 586.0, 1000.0, 592.0], 232.0),
            ],
        ),
        (
            590.0,
            [None, in_the_corners([260.0, 590.0, 1000.0, 600.0], 232.0)],
        ),
        (620.0, [None, None]),
    ] {
        assert_eq!(shape.pieces(bounds(row(top))), wanted, "{top}");
    }
}
