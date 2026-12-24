mod badge;
mod model;
mod sources;

pub use badge::{badge_for, BadgePolicy, TileBadge, TileBadgeKind};
pub use model::{
    build_tile, hue_for, os_families, DrawnArt, RevealFacts, TileAction, TileArt, TileInput,
    TileKind, TileModel,
};
