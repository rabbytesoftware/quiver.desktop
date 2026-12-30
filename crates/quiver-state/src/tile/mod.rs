mod badge;
mod button;
mod card_menu;
mod heading;
mod interface;
mod marks;
mod model;
mod sources;
mod stars;
mod working;

pub use badge::{badge_for, BadgePolicy, TileBadge, TileBadgeKind};
pub use button::CardButton;
pub use heading::heading;
pub use interface::Interface;
pub use marks::{Marks, PlatformFamily, PlatformMark, TileCorner};
pub use model::{
    build_tile, hue_for, initial_of, DrawnArt, TileArt, TileInput, TileKind, TileModel,
};
pub use stars::stars_text;
pub(crate) use working::runs_a_method_at_rest;
