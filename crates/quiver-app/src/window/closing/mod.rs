mod closed_by;
mod leaving;
mod open_windows;
pub(super) mod quitting;
mod tended_window;

pub use closed_by::ClosedBy;
pub use open_windows::close_window;
pub(super) use open_windows::{close_all_but, forget_closed, is_leaving, remember_all, tend};
pub(super) use tended_window::TendedWindow;
