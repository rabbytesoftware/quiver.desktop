mod geometry;
mod store;
mod theme;

pub use geometry::{
    rail_owns_controls, window_controls, ControlsEdge, SidebarSide, WindowControls, ROW_H,
};
pub use store::{
    normalise_side, normalise_width, ShellSettings, SHELL_STORAGE_KEY, SIDEBAR_DEFAULT,
    SIDEBAR_MAX, SIDEBAR_MIN,
};
pub use theme::WindowTheme;
