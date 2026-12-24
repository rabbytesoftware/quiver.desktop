use quiver_platform::{Colour, Tone};

pub(in super::super) const BLANK_PAGE: Colour = Colour {
    red: u8::MAX,
    green: u8::MAX,
    blue: u8::MAX,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageLook {
    pub tone: Tone,
    pub before_it_draws: Colour,
}

impl Default for PageLook {
    fn default() -> Self {
        Self {
            tone: Tone::Light,
            before_it_draws: BLANK_PAGE,
        }
    }
}
