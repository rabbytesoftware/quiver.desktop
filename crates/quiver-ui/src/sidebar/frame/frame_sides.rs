use gpui::{px, Corners, Pixels, Styled};
use quiver_theme::gradient::SidebarSide;

use crate::sidebar::frame::sidebar_place::SidebarPlace;

pub(crate) const PAGE_RADIUS: f32 = 14.0;

pub(crate) fn from_side<S: Styled>(
    element: S,
    side: SidebarSide,
    distance: f32,
) -> S {
    match side {
        SidebarSide::Left => element.left(px(distance)),
        SidebarSide::Right => element.right(px(distance)),
    }
}

pub fn page_corners(
    side: SidebarSide,
    place: SidebarPlace,
) -> Corners<Pixels> {
    corners_of(side, place, PAGE_RADIUS)
}

pub(crate) fn corners_of(
    side: SidebarSide,
    place: SidebarPlace,
    radius: f32,
) -> Corners<Pixels> {
    let round = px(radius);
    if place != SidebarPlace::Docked {
        return Corners::all(round);
    }
    let [left, right] = match side {
        SidebarSide::Left => [round, px(0.0)],
        SidebarSide::Right => [px(0.0), round],
    };
    Corners {
        top_left: left,
        bottom_left: left,
        top_right: right,
        bottom_right: right,
    }
}

pub(crate) fn rounded<S: Styled>(
    element: S,
    corners: Corners<Pixels>,
) -> S {
    element
        .rounded_tl(corners.top_left)
        .rounded_bl(corners.bottom_left)
        .rounded_tr(corners.top_right)
        .rounded_br(corners.bottom_right)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_docked_page_is_round_where_it_meets_the_sidebar_and_a_free_one_all_round() {
        let corners = |left: f32, right: f32| Corners {
            top_left: px(left),
            bottom_left: px(left),
            top_right: px(right),
            bottom_right: px(right),
        };
        for (side, place, wanted) in [
            (SidebarSide::Left, SidebarPlace::Docked, corners(14.0, 0.0)),
            (SidebarSide::Right, SidebarPlace::Docked, corners(0.0, 14.0)),
            (SidebarSide::Left, SidebarPlace::Hidden, corners(14.0, 14.0)),
            (
                SidebarSide::Right,
                SidebarPlace::Peeking,
                corners(14.0, 14.0),
            ),
        ] {
            assert_eq!(page_corners(side, place), wanted, "{side:?} {place:?}");
        }
    }
}
