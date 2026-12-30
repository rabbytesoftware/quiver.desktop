use super::geometry::{SidebarSide, HEADER_HEIGHT};

pub const CARD_INSET: f64 = 8.0;

const EDGE: f64 = 6.0;
const BOTTOM_CLEAR: f64 = 16.0;
const SLACK: f64 = 8.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PeekZone {
    pub window_width: f64,
    pub window_height: f64,
    pub card_width: f64,
    pub side: SidebarSide,
}

impl PeekZone {
    pub fn summons(
        &self,
        x: f64,
        y: f64,
    ) -> bool {
        (0.0..=EDGE).contains(&self.distance_from_edge(x))
            && y >= HEADER_HEIGHT
            && y <= self.window_height - BOTTOM_CLEAR
    }

    pub fn keeps(
        &self,
        x: f64,
        y: f64,
    ) -> bool {
        let across = 0.0..=CARD_INSET + self.card_width + SLACK;
        let down = 0.0..=self.window_height;
        across.contains(&self.distance_from_edge(x)) && down.contains(&y)
    }

    fn distance_from_edge(
        &self,
        x: f64,
    ) -> f64 {
        match self.side {
            SidebarSide::Left => x,
            SidebarSide::Right => self.window_width - x,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(side: SidebarSide) -> PeekZone {
        PeekZone {
            window_width: 1200.0,
            window_height: 800.0,
            card_width: 294.0,
            side,
        }
    }

    #[test]
    fn the_edge_below_the_header_brings_the_sidebar_in() {
        for (name, side, x, y, expected) in [
            ("under the header", SidebarSide::Left, 0.0, 44.0, true),
            ("in the header", SidebarSide::Left, 0.0, 43.0, false),
            ("above the corner", SidebarSide::Left, 6.0, 784.0, true),
            ("in the corner", SidebarSide::Left, 0.0, 785.0, false),
            ("off the edge", SidebarSide::Left, 7.0, 400.0, false),
            ("out of the window", SidebarSide::Left, -1.0, 400.0, false),
            ("right edge", SidebarSide::Right, 1194.0, 400.0, true),
            (
                "out of the window on the right",
                SidebarSide::Right,
                1201.0,
                400.0,
                false,
            ),
            (
                "off the right edge",
                SidebarSide::Right,
                1193.0,
                400.0,
                false,
            ),
        ] {
            assert_eq!(zone(side).summons(x, y), expected, "{name}");
        }
    }

    #[test]
    fn the_card_stays_until_the_pointer_is_eight_pixels_past_it_on_any_side() {
        for (side, x, y, expected) in [
            (SidebarSide::Left, 310.0, 400.0, true),
            (SidebarSide::Left, 311.0, 400.0, false),
            (SidebarSide::Left, 0.0, 400.0, true),
            (SidebarSide::Left, -1.0, 400.0, false),
            (SidebarSide::Left, 100.0, -1.0, false),
            (SidebarSide::Left, 100.0, 801.0, false),
            (SidebarSide::Right, 890.0, 400.0, true),
            (SidebarSide::Right, 889.0, 400.0, false),
            (SidebarSide::Right, 1201.0, 400.0, false),
        ] {
            assert_eq!(zone(side).keeps(x, y), expected, "{side:?} at {x}, {y}");
        }
    }
}
