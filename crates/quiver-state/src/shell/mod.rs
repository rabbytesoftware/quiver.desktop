mod geometry;
mod keyboard_place;
mod peek_zone;
mod sidebar_presence;
mod store;
mod theme;
mod window_buttons;

pub use geometry::{header_inset, page_inset, SidebarSide, HEADER_HEIGHT};
pub use keyboard_place::KeyboardPlace;
pub use peek_zone::{PeekZone, CARD_INSET};
pub use sidebar_presence::SidebarPresence;
pub use store::{
    normalise_side, normalise_width, settled_width, widest_in, ShellSettings, SHELL_STORAGE_KEY,
    SIDEBAR_DEFAULT, SIDEBAR_MAX, SIDEBAR_MIN,
};
pub use theme::WindowTheme;
pub use window_buttons::WindowButtons;
