use super::keyboard_place::KeyboardPlace;
use super::peek_zone::PeekZone;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SidebarPresence {
    #[default]
    Docked,
    Hidden,
    Peeking,
}

impl SidebarPresence {
    pub fn is_docked(self) -> bool {
        self == Self::Docked
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Docked => Self::Hidden,
            Self::Hidden | Self::Peeking => Self::Docked,
        }
    }

    pub fn after_pointer(
        self,
        zone: &PeekZone,
        (x, y): (f64, f64),
        keyboard: KeyboardPlace,
    ) -> Self {
        let is_held = keyboard == KeyboardPlace::InSidebar || zone.keeps(x, y);
        match self {
            Self::Hidden if zone.summons(x, y) => Self::Peeking,
            Self::Peeking if !is_held => Self::Hidden,
            unchanged => unchanged,
        }
    }

    pub fn after_keyboard(
        self,
        zone: &PeekZone,
        (x, y): (f64, f64),
        keyboard: KeyboardPlace,
    ) -> Self {
        match (self, keyboard) {
            (Self::Hidden, KeyboardPlace::InSidebar) => Self::Peeking,
            (Self::Peeking, KeyboardPlace::Elsewhere) if !zone.keeps(x, y) => Self::Hidden,
            _ => self,
        }
    }

    pub fn after_page_touch(self) -> Self {
        match self {
            Self::Peeking => Self::Hidden,
            unchanged => unchanged,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::geometry::SidebarSide;
    use super::*;
    use KeyboardPlace::{Elsewhere, InSidebar};
    use SidebarPresence::{Docked, Hidden, Peeking};

    #[test]
    fn the_header_button_hides_a_docked_sidebar_and_docks_any_other() {
        for (from, expected) in [(Docked, Hidden), (Hidden, Docked), (Peeking, Docked)] {
            assert_eq!(from.toggled(), expected, "{from:?}");
        }
    }

    const ZONE: PeekZone = PeekZone {
        window_width: 1200.0,
        window_height: 800.0,
        card_width: 294.0,
        side: SidebarSide::Left,
    };

    #[test]
    fn the_pointer_brings_a_hidden_sidebar_in_and_leaving_it_sends_it_away() {
        for (from, x, keyboard, expected) in [
            (Hidden, 3.0, Elsewhere, Peeking),
            (Hidden, 200.0, Elsewhere, Hidden),
            (Peeking, 200.0, Elsewhere, Peeking),
            (Peeking, 600.0, Elsewhere, Hidden),
            (Peeking, 600.0, InSidebar, Peeking),
            (Docked, 3.0, Elsewhere, Docked),
        ] {
            assert_eq!(
                from.after_pointer(&ZONE, (x, 400.0), keyboard),
                expected,
                "{from:?} at {x}, {keyboard:?}"
            );
        }
    }

    #[test]
    fn the_keyboard_brings_a_hidden_sidebar_in_and_leaving_it_sends_it_away() {
        for (from, x, keyboard, expected) in [
            (Hidden, 600.0, InSidebar, Peeking),
            (Hidden, 600.0, Elsewhere, Hidden),
            (Peeking, 600.0, InSidebar, Peeking),
            (Peeking, 600.0, Elsewhere, Hidden),
            (Peeking, 200.0, Elsewhere, Peeking),
            (Docked, 600.0, InSidebar, Docked),
            (Docked, 600.0, Elsewhere, Docked),
        ] {
            assert_eq!(
                from.after_keyboard(&ZONE, (x, 400.0), keyboard),
                expected,
                "{from:?} at {x}, {keyboard:?}"
            );
        }
    }

    #[test]
    fn touching_the_page_sends_only_a_peeking_sidebar_away() {
        for (from, expected) in [(Peeking, Hidden), (Hidden, Hidden), (Docked, Docked)] {
            assert_eq!(from.after_page_touch(), expected, "{from:?}");
        }
    }
}
