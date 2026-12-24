use gpui::prelude::*;
use gpui::{px, Div, Stateful};

use crate::surfaces::modals::placement::Placement;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SheetSide {
    Top,
    Bottom,
    Left,
    #[default]
    Right,
}

impl SheetSide {
    pub(crate) fn placement(self) -> Placement {
        match self {
            Self::Right => Placement::Right,
            Self::Left => Placement::Left,
            Self::Top => Placement::Top,
            Self::Bottom => Placement::Bottom,
        }
    }

    pub(crate) fn sized(
        self,
        popup: Stateful<Div>,
        width: f32,
    ) -> Stateful<Div> {
        match self {
            Self::Right => popup.w(px(width)).h_full().border_l_1(),
            Self::Left => popup.w(px(width)).h_full().border_r_1(),
            Self::Top => popup.w_full().max_h_full().border_b_1(),
            Self::Bottom => popup.w_full().max_h_full().border_t_1(),
        }
    }
}
