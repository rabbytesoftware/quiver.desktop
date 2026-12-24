//! GPUI components, one file per Coss component, plus the gallery.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub use style::edge::{control_edge, inner_highlight, lower_edge, upper_edge};
pub use style::elevation::{shadow_lg, shadow_md, shadow_sm, shadow_xs};
mod controls;
mod error;
mod gallery;
pub mod inspect;
mod pictures;
mod spinners;
mod style;
mod surfaces;
mod text;
mod tiles;
pub use surfaces::layer::{layer, Layer};

pub use controls::button::Button;
pub use controls::button_style::{ButtonSize, ButtonVariant};
pub use controls::input::{Input, InputEvent, InputState};
pub use controls::number_field::NumberField;
pub use controls::search_input::SearchInput;
pub use controls::select::{Select, SelectOption, SelectSize};
pub use controls::slider::Slider;
pub use controls::switch::{Switch, SwitchSize};
pub use controls::tabs::{Orientation, TabItem, Tabs, TabsVariant};
pub use controls::wavy_line::WavyLine;
pub use error::{Error, Result};
pub use gallery::{load_fonts, run_gallery};
pub use pictures::avatar::Avatar;
pub use pictures::clipped_disc::{clipped_disc, clipped_rect};
pub use pictures::icon::{icon, icon_with_stroke, Glyph};
pub use pictures::photo::Photo;
pub use pictures::status_glyph::{GlyphKind, StatusGlyph};
pub use spinners::flicker_spinner::FlickerSpinner;
pub use spinners::progress_button::ProgressButton;
pub use spinners::spinner::Spinner;
pub use style::palette::Palette;
pub use style::theme::{install, window_root, ActiveQuiver, QuiverTheme};
pub use surfaces::context_menu::ContextMenu;
pub use surfaces::dialog::{
    Dialog, DialogDescription, DialogFooter, DialogFooterBare, DialogHeader, DialogPanel,
    DialogTitle,
};
pub use surfaces::frame::{
    Frame, FrameDescription, FrameFooter, FrameHeader, FramePanel, FrameTitle,
};
pub use surfaces::menu::{Menu, MenuAlign, MenuEntry, MenuItem};
pub use surfaces::scroll_area::ScrollArea;
pub use surfaces::sheet::{
    Sheet, SheetDescription, SheetFooter, SheetHeader, SheetPanel, SheetSide, SheetTitle,
    SheetVariant,
};
pub use surfaces::tooltip::{tooltip, Tip, TipExt, TooltipPopup};
pub use text::label::Label;
pub use text::page_header::PageHeader;
pub use text::section_header::SectionHeader;
pub use text::tracked::TrackedText;
pub use tiles::badge::{Badge, BadgeSize, BadgeVariant};
pub use tiles::tile::{Tile, TileArtKind, TileSize, TileStart};
pub use tiles::tile_art::{banner_photo, card_stand_in, monogram, CardArt};
pub use tiles::tile_badge::{TileBadge, TileStatus};
pub use tiles::tile_lift::{TileReveal, REVEAL};
