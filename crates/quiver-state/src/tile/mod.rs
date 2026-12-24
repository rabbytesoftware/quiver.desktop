//! The one tile component's model (new design, `TileAfter`): used by Home, Search, Library,
//! Collections, Collection detail and Recommended.
//!
//! Badge on the art top-right, caption = description only, hover shows title and tags for banner tiles,
//! hover Start button top-right. A tile renders what [`TileModel`] says and decides nothing.

mod badge;
mod button;
mod interface;
mod marks;
mod model;
mod sources;

pub use badge::{badge_for, BadgePolicy, TileBadge, TileBadgeKind};
pub use button::CardButton;
pub use interface::Interface;
pub use marks::{
    AcceptedType, Extends, Marks, MarksBook, PlatformFamily, PlatformMark, TileCorner,
};
pub use model::{
    build_tile, hue_for, os_families, DrawnArt, HoverContent, RevealFacts, TileAction, TileArt,
    TileInput, TileKind, TileModel,
};
