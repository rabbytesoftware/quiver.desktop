#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod badges;
mod controls;
mod gallery;
pub mod inspect;
mod motion;
mod pictures;
mod progress;
mod spinners;
mod style;
mod surfaces;
mod text;
mod tiles;
pub use surfaces::layer::{layer, Layer};

pub use badges::badge::Badge;
pub use badges::badge_tone::BadgeTone;
pub use badges::tag::Tag;
pub use badges::tag_tone::TagTone;
pub use controls::button::{Button, ButtonSize};
pub use controls::button_look::{BannerRole, ButtonTone};
pub use controls::icon_button::{IconButton, IconButtonLook};
pub use controls::input::{Input, InputEvent, InputLook, InputState};
pub use controls::number_field::NumberField;
pub use controls::search_input::{PathPart, SearchInput};
pub use controls::select::Select;
pub use controls::select_look::SelectLook;
pub use controls::select_option::SelectOption;
pub use controls::slider::Slider;
pub use controls::switch::Switch;
pub use controls::tab_item::TabItem;
pub use controls::tabs::Tabs;
pub use gallery::{load_fonts, run_gallery};
pub use pictures::arrow_icon::ArrowIcon;
pub use pictures::assets::assets;
pub use pictures::avatar::Avatar;
pub use pictures::dot_pattern::dot_pattern;
pub use pictures::icon::Icon;
pub use pictures::icon_name::IconName;
pub use pictures::photo::Photo;
pub use progress::progress_block::ProgressBlock;
pub use spinners::flicker_spinner::FlickerSpinner;
pub use spinners::status_glyph::{GlyphKind, StatusGlyph};
pub use style::palette::Palette;
pub use style::theme::{install, window_root, ActiveQuiver, QuiverTheme};
pub use surfaces::dialog::{
    Dialog, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogTitle,
};
pub use surfaces::menu_line::MenuLine;
pub use surfaces::scroll_area::ScrollArea;
pub use surfaces::sheet::{
    Sheet, SheetDescription, SheetFooter, SheetHeader, SheetPanel, SheetSide, SheetTitle,
    SheetVariant,
};
pub use surfaces::system_menu::{install_menu, open_menu, PickFn, SystemMenu};
pub use surfaces::tooltip::{tooltip, Tip, TipExt, TooltipPopup};
pub use text::page_header::PageHeader;
pub use text::section_header::SectionHeader;
pub use text::tracked::TrackedText;
pub use tiles::level::Level;
pub use tiles::level_meter::LevelMeter;
pub use tiles::parent_badge::ParentBadge;
pub use tiles::system::System;
pub use tiles::tile::Tile;
pub use tiles::tile_action::TileAction;
pub use tiles::tile_art::TileArt;
pub use tiles::tile_strip::TileStrip;
