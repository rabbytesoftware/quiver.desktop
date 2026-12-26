use crate::art::DrawnTone;
use crate::color::Color;
use crate::gradient::Backing;
use crate::mode::Mode;
use crate::signals::Signals;
use crate::tint::Tint;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub ground: Color,
    pub pane: Color,
    pub solid: Color,
    pub card: Color,
    pub foreground: Color,
    pub muted_foreground: Color,
    pub line: Color,
    pub soft: Color,
    pub soft_strong: Color,
    pub tint: Color,
    pub tint_foreground: Color,
    pub block: Color,
    pub block_deep: Color,
    pub on_white: Color,
    pub console: Color,
    pub drawn: DrawnTone,
    pub signals: Signals,
    pub sidebar_foreground: Color,
    pub sidebar_muted_foreground: Color,
    pub sidebar_line: Color,
    pub sidebar_soft: Color,
    pub sidebar_soft_strong: Color,
    pub sidebar_selected: Color,
    pub sidebar_selected_foreground: Color,
    pub sidebar_selected_muted_foreground: Color,
    pub sidebar_tab: Color,
    pub sidebar_tab_foreground: Color,
    pub drop_line: Color,
}

impl Tokens {
    pub const ROW_WASH: f32 = 0.08;
    pub const BAR_WASH: f32 = 0.07;
    pub const RESTING_TAB_INK: f32 = 0.7;

    pub fn neutral(
        mode: Mode,
        backing: Backing,
    ) -> Self {
        Tint::neutral_tokens(mode, backing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oklch::Oklch;

    #[test]
    fn the_neutral_look_is_the_one_on_the_boards() {
        let light = Tokens::neutral(Mode::Light, Backing::Opaque);
        let dark = Tokens::neutral(Mode::Dark, Backing::Opaque);
        let lightness = |color| Oklch::of(color).l;
        let read = [light.pane, light.tint, dark.pane, dark.tint].map(lightness);
        for (found, wanted) in read.into_iter().zip([0.986, 0.22, 0.205, 0.93]) {
            assert!((found - wanted).abs() < 0.002, "{read:?}");
        }
    }
}
