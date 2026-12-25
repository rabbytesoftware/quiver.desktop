use gpui::{Div, Hsla, ParentElement, Stateful, Styled};
use quiver_theme::{Radius, Tokens};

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
        let ink = palette.sidebar_foreground;
        match self {
            Self::Plain => row,
            Self::Open => row.bg(hover_wash(palette)),
            Self::Selected => row
                .bg(palette.sidebar_selected)
                .shadow(elevation::raised())
                .child(Edge::hairline(palette.sidebar_line, Radius::ROW).outside_a_border(BORDER)),
            Self::Nesting => row
                .bg(palette.tint.opacity(NESTING_WASH))
                .border_color(palette.tint.opacity(NESTING_LINE)),
            Self::Editing => row.bg(palette.sidebar_selected).border_color(palette.tint),
            Self::Carried => row
                .bg(palette.card)
                .shadow(elevation::carried())
                .child(Edge::around(palette.line, Radius::ROW).outside_a_border(BORDER))
                .opacity(CARRIED_OPACITY),
            Self::EmptySlot => row.border_dashed().border_color(ink.opacity(SLOT_LINE)),
            Self::LitSlot => row.border_dashed().border_color(ink.opacity(LIT_SLOT_LINE)),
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
    palette.sidebar_foreground.opacity(Tokens::ROW_WASH)
}
