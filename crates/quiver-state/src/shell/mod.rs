mod geometry;
mod peek_zone;
mod sidebar_presence;
mod store;
mod theme;
mod window_buttons;

pub use geometry::{header_inset, rail_owns_controls, SidebarSide, HEADER_HEIGHT};
pub use peek_zone::{PeekZone, CARD_INSET};
pub use sidebar_presence::SidebarPresence;
pub use store::{
    normalise_side, normalise_width, settled_width, widest_in, ShellSettings, SHELL_STORAGE_KEY,
    SIDEBAR_DEFAULT, SIDEBAR_MAX, SIDEBAR_MIN,
};
pub use theme::{normalise_theme_preference, ThemePreference, THEME_STORAGE_KEY};
pub use window_buttons::WindowButtons;
