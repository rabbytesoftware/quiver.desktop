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
        x: f64,
        y: f64,
    ) -> Self {
        match self {
            Self::Hidden if zone.summons(x, y) => Self::Peeking,
            Self::Peeking if !zone.keeps(x) => Self::Hidden,
            unchanged => unchanged,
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
    use SidebarPresence::{Docked, Hidden, Peeking};

    #[test]
    fn the_header_button_hides_a_docked_sidebar_and_docks_any_other() {
        for (from, expected) in [(Docked, Hidden), (Hidden, Docked), (Peeking, Docked)] {
            assert_eq!(from.toggled(), expected, "{from:?}");
        }
    }

    #[test]
    fn the_pointer_brings_a_hidden_sidebar_in_and_leaving_it_sends_it_away() {
        let zone = PeekZone {
            window_width: 1200.0,
            window_height: 800.0,
            card_width: 294.0,
            side: SidebarSide::Left,
        };
        for (from, x, expected) in [
            (Hidden, 3.0, Peeking),
            (Hidden, 200.0, Hidden),
            (Peeking, 200.0, Peeking),
            (Peeking, 600.0, Hidden),
            (Docked, 3.0, Docked),
        ] {
            assert_eq!(
                from.after_pointer(&zone, x, 400.0),
                expected,
                "{from:?} at {x}"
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
