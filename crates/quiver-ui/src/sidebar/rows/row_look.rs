use gpui::prelude::*;
use gpui::{AnyElement, Div, Hsla, Stateful};
use quiver_theme::{Radius, Tokens};

use crate::sidebar::rows::dashed_outline::dashed_outline;
use crate::style::elevation;
use crate::style::palette::Palette;
use crate::surfaces::edge::Edge;

pub(crate) const BORDER: f32 = 1.0;
const NESTING_WASH: f32 = 0.16;
const NESTING_LINE: f32 = 0.55;
const SLOT_LINE: f32 = 0.24;
const LIT_SLOT_LINE: f32 = 0.7;
const CARRIED_OPACITY: f32 = 0.94;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowLook {
    #[default]
    Plain,
    Open,
    Selected,
    Nesting,
    Editing,
    Carried,
    EmptySlot,
    LitSlot,
}

impl RowLook {
    pub(crate) fn dress(
        self,
        row: Stateful<Div>,
        palette: &Palette,
    ) -> Stateful<Div> {
        match self {
            Self::Open => row.bg(hover_wash(palette)),
            Self::Selected => row
                .bg(palette.on_glass(palette.sidebar_selected))
                .shadow(elevation::raised())
                .child(
                    Edge::hairline(palette.on_glass(palette.sidebar_line), Radius::ROW)
                        .outside_a_border(BORDER),
                ),
            Self::Nesting => row
                .bg(palette.on_glass(palette.tint.opacity(NESTING_WASH)))
                .border_color(palette.on_glass(palette.tint.opacity(NESTING_LINE))),
            Self::Editing => row.bg(palette.on_glass(palette.sidebar_selected)),
            Self::Carried => row
                .bg(palette.card)
                .shadow(elevation::carried())
                .child(Edge::around(palette.line, Radius::ROW).outside_a_border(BORDER))
                .opacity(CARRIED_OPACITY),
            Self::Plain | Self::EmptySlot | Self::LitSlot => row,
        }
    }

    pub(crate) fn outline(
        self,
        palette: &Palette,
    ) -> Option<AnyElement> {
        let line = |share: f32| palette.on_glass(palette.sidebar_foreground.opacity(share));
        match self {
            Self::Editing => Some(
                Edge::around(palette.tint, Radius::ROW)
                    .outside_a_border(BORDER)
                    .into_any_element(),
            ),
            Self::EmptySlot => Some(dashed_outline(line(SLOT_LINE)).into_any_element()),
            Self::LitSlot => Some(dashed_outline(line(LIT_SLOT_LINE)).into_any_element()),
            _ => None,
        }
    }

    pub(crate) fn ink(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Selected | Self::Editing => palette.sidebar_selected_foreground,
            Self::Carried => palette.foreground,
            Self::EmptySlot => palette.sidebar_muted_foreground,
            Self::Plain | Self::Open | Self::Nesting | Self::LitSlot => palette.sidebar_foreground,
        }
    }

    pub(crate) fn note_ink(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Selected | Self::Editing => palette.sidebar_selected_muted_foreground,
            Self::Carried => palette.muted_foreground,
            _ => palette.sidebar_muted_foreground,
        }
    }

    pub(crate) fn washed(
        self,
        wash: Hsla,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Selected | Self::Editing | Self::Carried => wash,
            _ => palette.on_glass(wash),
        }
    }

    pub(crate) fn is_pressed_to_open(self) -> bool {
        matches!(
            self,
            Self::Plain | Self::Open | Self::Selected | Self::Nesting
        )
    }

    pub(crate) fn washes_on_hover(self) -> bool {
        matches!(self, Self::Plain | Self::Open)
    }
}

pub(crate) fn hover_wash(palette: &Palette) -> Hsla {
    palette.on_glass(palette.sidebar_foreground.opacity(Tokens::ROW_WASH))
}
