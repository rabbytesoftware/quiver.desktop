use super::{SidebarPresence, WindowButtons};
use crate::sidebar::Overview;

pub const HEADER_HEIGHT: f64 = 44.0;

const HEADER_INSET: f64 = 8.0;
const WINDOW_BUTTONS_INSET: f64 = 78.0;
const PAGE_UNDER_THE_BUTTONS: f64 = 28.0;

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
    buttons: WindowButtons,
    side: SidebarSide,
) -> bool {
    buttons == WindowButtons::OverTheApp && side == SidebarSide::Left
}

pub fn header_inset(
    buttons: WindowButtons,
    side: SidebarSide,
    overview: Overview,
) -> f64 {
    if rail_owns_controls(buttons, side) && !overview.is_open() {
        return WINDOW_BUTTONS_INSET;
    }
    HEADER_INSET
}

pub fn page_inset(
    buttons: WindowButtons,
    side: SidebarSide,
    sidebar: SidebarPresence,
) -> f64 {
    if buttons == WindowButtons::InATitleBar {
        return 0.0;
    }
    match (side, sidebar) {
        (SidebarSide::Left, SidebarPresence::Docked) => 0.0,
        _ => PAGE_UNDER_THE_BUTTONS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_buttons_sit_over_a_left_sidebar_where_there_is_no_title_bar() {
        for (buttons, side, expected) in [
            (WindowButtons::OverTheApp, SidebarSide::Left, true),
            (WindowButtons::OverTheApp, SidebarSide::Right, false),
            (WindowButtons::InATitleBar, SidebarSide::Left, false),
        ] {
            assert_eq!(rail_owns_controls(buttons, side), expected, "{side:?}");
        }
    }

    #[test]
    fn the_header_leaves_room_for_the_window_buttons_until_the_overview_opens() {
        for (buttons, side, overview, expected) in [
            (
                WindowButtons::OverTheApp,
                SidebarSide::Left,
                Overview::Closed,
                78.0,
            ),
            (
                WindowButtons::OverTheApp,
                SidebarSide::Left,
                Overview::Open,
                8.0,
            ),
            (
                WindowButtons::OverTheApp,
                SidebarSide::Right,
                Overview::Closed,
                8.0,
            ),
            (
                WindowButtons::InATitleBar,
                SidebarSide::Left,
                Overview::Closed,
                8.0,
            ),
        ] {
            assert_eq!(
                header_inset(buttons, side, overview),
                expected,
                "{buttons:?}, {side:?}, {overview:?}"
            );
        }
    }

    #[test]
    fn a_page_under_the_window_buttons_starts_lower() {
        let over = WindowButtons::OverTheApp;
        for (buttons, side, sidebar, expected) in [
            (over, SidebarSide::Left, SidebarPresence::Docked, 0.0),
            (over, SidebarSide::Left, SidebarPresence::Hidden, 28.0),
            (over, SidebarSide::Left, SidebarPresence::Peeking, 28.0),
            (over, SidebarSide::Right, SidebarPresence::Docked, 28.0),
            (
                WindowButtons::InATitleBar,
                SidebarSide::Right,
                SidebarPresence::Hidden,
                0.0,
            ),
        ] {
            assert_eq!(
                page_inset(buttons, side, sidebar),
                expected,
                "{buttons:?}, {side:?}, {sidebar:?}"
            );
        }
    }

    #[test]
    fn the_other_side_is_the_opposite() {
        assert_eq!(SidebarSide::Left.opposite(), SidebarSide::Right);
        assert_eq!(SidebarSide::Right.opposite(), SidebarSide::Left);
    }
}
