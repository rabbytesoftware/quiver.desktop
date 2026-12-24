//! The window shell: rail side and width, theme preference, traffic-light geometry
//! (port of `src/features/shell`). Persisted values are exposed as plain `normalise_*` functions;
//! storing them is the persistence layer's job.

mod geometry;
mod peek_zone;
mod sidebar_presence;
mod store;
mod theme;

pub use geometry::{header_inset, rail_owns_controls, SidebarSide, HEADER_HEIGHT};
pub use peek_zone::{PeekZone, CARD_INSET};
pub use sidebar_presence::SidebarPresence;
pub use store::{
    normalise_side, normalise_width, settled_width, widest_in, ShellSettings, SHELL_STORAGE_KEY,
    SIDEBAR_DEFAULT, SIDEBAR_MAX, SIDEBAR_MIN,
};
pub use theme::{normalise_theme_preference, ThemePreference, THEME_STORAGE_KEY};
