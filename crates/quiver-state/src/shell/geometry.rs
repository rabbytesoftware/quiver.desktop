use crate::sidebar::Overview;

pub const HEADER_HEIGHT: f64 = 44.0;

const HEADER_INSET: f64 = 8.0;
const WINDOW_BUTTONS_INSET: f64 = 78.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

impl SidebarSide {
    pub fn as_stored(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub(crate) fn growth_sign(self) -> f64 {
        match self {
            Self::Left => 1.0,
            Self::Right => -1.0,
        }
    }
}

pub fn rail_owns_controls(
    is_macos: bool,
    side: SidebarSide,
) -> bool {
    is_macos && side == SidebarSide::Left
}

pub fn header_inset(
    is_macos: bool,
    side: SidebarSide,
    overview: Overview,
) -> f64 {
    if rail_owns_controls(is_macos, side) && !overview.is_open() {
        return WINDOW_BUTTONS_INSET;
    }
    HEADER_INSET
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_buttons_sit_over_a_left_sidebar_on_macos_only() {
        for (is_macos, side, expected) in [
            (true, SidebarSide::Left, true),
            (true, SidebarSide::Right, false),
            (false, SidebarSide::Left, false),
        ] {
            assert_eq!(rail_owns_controls(is_macos, side), expected, "{side:?}");
        }
    }

    #[test]
    fn the_header_leaves_room_for_the_window_buttons_until_the_overview_opens() {
        for (is_macos, side, overview, expected) in [
            (true, SidebarSide::Left, Overview::Closed, 78.0),
            (true, SidebarSide::Left, Overview::Open, 8.0),
            (true, SidebarSide::Right, Overview::Closed, 8.0),
            (false, SidebarSide::Left, Overview::Closed, 8.0),
        ] {
            assert_eq!(
                header_inset(is_macos, side, overview),
                expected,
                "macos {is_macos}, {side:?}, {overview:?}"
            );
        }
    }

    #[test]
    fn the_other_side_is_the_opposite() {
        assert_eq!(SidebarSide::Left.opposite(), SidebarSide::Right);
        assert_eq!(SidebarSide::Right.opposite(), SidebarSide::Left);
    }
}
